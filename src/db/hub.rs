//! Lance datasets on the Hugging Face Hub, read through Lance's `hf://`
//! object store. They open read-only: joust queries them over HTTPS and never
//! writes to them.
//!
//! Hub datasets keep their `.lance` tables in different places (most under
//! `data/`, some at the top of the repository), so [`open`] looks for the
//! folder that holds them.

use anyhow::{Result, anyhow, bail};

use super::LocalDatabase;

const SCHEME: &str = "hf://";

/// Where Hub datasets usually keep their tables, relative to the folder
/// given.
const DATA_FOLDER: &str = "data";

/// Whether `uri` is on the Hugging Face Hub.
pub fn is_hub_uri(uri: &str) -> bool {
    uri.starts_with(SCHEME)
}

/// A Hub dataset's `owner/name` (and folder), from its `hf://datasets/…` URI.
pub fn dataset_path(uri: &str) -> Option<&str> {
    uri.strip_prefix(SCHEME)?.strip_prefix("datasets/")
}

/// Turns a dataset as typed in the Open dialog into an `hf://datasets/…`
/// URI. Accepts `owner/name`, optionally followed by a folder
/// (`owner/name/data`), an `hf://datasets/…` URI, or the dataset's
/// huggingface.co address (a `tree/main/<folder>` address picks a folder).
pub fn dataset_uri(input: &str) -> Result<String> {
    let input = input.trim();
    if input.is_empty() {
        bail!("Enter a Hugging Face dataset, such as lance-format/laion-1m");
    }
    let mut segments: Vec<&str> = if let Some(rest) = input.strip_prefix(SCHEME) {
        let Some(path) = rest.strip_prefix("datasets/") else {
            bail!("only datasets can be opened: hf://datasets/<owner>/<name>");
        };
        split(path)
    } else if let Some(path) = site_path(input) {
        let Some(path) = path.strip_prefix("datasets/") else {
            bail!("only datasets can be opened: huggingface.co/datasets/<owner>/<name>");
        };
        let mut segments = split(path);
        // `…/tree/<revision>/<folder>` (or `blob/…`) names a folder; other
        // pages (`viewer`, `discussions`, …) open the dataset.
        if segments.len() > 2 {
            match segments[2] {
                "tree" | "blob" => {
                    let revision = segments.get(3).copied().unwrap_or("main");
                    if revision != "main" {
                        bail!("only a dataset's main branch can be opened, not {revision}");
                    }
                    segments.drain(2..segments.len().min(4));
                }
                _ => segments.truncate(2),
            }
        }
        segments
    } else {
        split(input)
    };

    if segments.len() < 2 {
        bail!("{input} is not a dataset: give it as <owner>/<name>");
    }
    for name in &segments[..2] {
        if !name
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.'))
            || name.starts_with('.')
        {
            bail!("{name:?} is not a valid Hugging Face owner or dataset name");
        }
    }
    if let Some(folder) = segments[2..].iter().find(|folder| {
        matches!(**folder, "." | "..")
            || folder
                .chars()
                .any(|c| c.is_whitespace() || matches!(c, '?' | '#' | '%' | '\\'))
    }) {
        bail!("{folder:?} is not a folder joust can open");
    }
    segments.insert(0, "datasets");
    Ok(format!("{SCHEME}{}", segments.join("/")))
}

/// A huggingface.co address's path, without its query or fragment.
fn site_path(input: &str) -> Option<&str> {
    let address = input
        .strip_prefix("https://")
        .or_else(|| input.strip_prefix("http://"))
        .unwrap_or(input);
    let address = address.strip_prefix("www.").unwrap_or(address);
    let path = address
        .strip_prefix("huggingface.co/")
        .or_else(|| address.strip_prefix("hf.co/"))?;
    Some(path.split(['?', '#']).next().unwrap_or_default())
}

fn split(path: &str) -> Vec<&str> {
    path.split('/')
        .filter(|segment| !segment.is_empty())
        .collect()
}

/// Opens the folder at `uri` that holds Lance tables: `uri` itself, else its
/// `data/` folder. A table's own path (`…/train.lance`) opens the folder the
/// table is in.
pub async fn open(uri: &str) -> Result<LocalDatabase> {
    let uri = uri.trim_end_matches('/');
    let base = match uri.rsplit_once('/') {
        Some((parent, last)) if last.ends_with(".lance") => parent,
        _ => uri,
    };
    let candidates = [base.to_string(), format!("{base}/{DATA_FOLDER}")];
    for candidate in &candidates {
        let database = LocalDatabase::open(candidate).await?;
        if !database.table_names().await?.is_empty() {
            return Ok(database);
        }
    }
    // The Hub lists a missing dataset (and a private one, to someone who
    // can't see it) as empty rather than failing.
    Err(anyhow!(
        "found no Lance tables in {} or {}. Check the dataset's name, and give the folder \
         that holds its .lance directories if they are elsewhere. Gated and private datasets \
         need $HF_TOKEN (or $HUGGINGFACE_TOKEN) set before joust starts",
        candidates[0],
        candidates[1]
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::{Database, quote_ident};

    #[test]
    fn dataset_uris() {
        for (input, uri) in [
            (
                "lance-format/laion-1m",
                "hf://datasets/lance-format/laion-1m",
            ),
            (
                "  lance-format/laion-1m/data/ ",
                "hf://datasets/lance-format/laion-1m/data",
            ),
            (
                "hf://datasets/lance-format/laion-1m/data/train.lance",
                "hf://datasets/lance-format/laion-1m/data/train.lance",
            ),
            (
                "https://huggingface.co/datasets/lance-format/laion-1m",
                "hf://datasets/lance-format/laion-1m",
            ),
            (
                "huggingface.co/datasets/lance-format/laion-1m/tree/main/data",
                "hf://datasets/lance-format/laion-1m/data",
            ),
            (
                "https://www.huggingface.co/datasets/a/b/tree/main",
                "hf://datasets/a/b",
            ),
            (
                "https://hf.co/datasets/a/b.c_d/viewer/default/train?q=1",
                "hf://datasets/a/b.c_d",
            ),
            (
                "http://huggingface.co/datasets/a/b#top",
                "hf://datasets/a/b",
            ),
        ] {
            assert_eq!(dataset_uri(input).unwrap(), uri, "{input}");
        }
    }

    #[test]
    fn refused_dataset_uris() {
        for (input, error) in [
            ("", "Enter a Hugging Face dataset"),
            ("laion-1m", "give it as <owner>/<name>"),
            ("hf://models/a/b", "only datasets"),
            ("https://huggingface.co/a/b", "only datasets"),
            (
                "https://huggingface.co/datasets/a/b/tree/v2/data",
                "main branch",
            ),
            ("a b/c", "not a valid"),
            ("../c", "not a valid"),
            ("a/b/../secrets", "not a folder"),
            ("a/b/my folder", "not a folder"),
        ] {
            let message = dataset_uri(input).unwrap_err().to_string();
            assert!(message.contains(error), "{input}: {message}");
        }
        assert!(is_hub_uri("hf://datasets/a/b"));
        assert!(!is_hub_uri("/data/hf/a.lancedb"));
        assert_eq!(dataset_path("hf://datasets/a/b/data"), Some("a/b/data"));
        assert_eq!(dataset_path("hf://models/a/b"), None);
    }

    /// Writes a one-row table `name` into the database at `folder`.
    async fn table_in(folder: &std::path::Path, name: &str) {
        lancedb::connect(folder.to_str().unwrap())
            .execute()
            .await
            .unwrap()
            .create_table(name, crate::test_support::numbers_batch(1))
            .execute()
            .await
            .unwrap();
    }

    #[tokio::test]
    async fn finds_the_folder_with_tables() {
        let dir = tempfile::tempdir().unwrap();
        let repo = dir.path().join("repo");
        table_in(&repo.join("data"), "train").await;
        let repo = repo.to_str().unwrap();

        // The repository's data/ folder, from the repository or a table.
        let database = open(repo).await.unwrap();
        assert_eq!(database.uri(), format!("{repo}/data"));
        assert!(!database.read_only(), "only Hub datasets are read-only");
        let database = open(&format!("{repo}/data/train.lance/")).await.unwrap();
        assert_eq!(database.uri(), format!("{repo}/data"));
        // Tables at the top win over data/.
        table_in(std::path::Path::new(repo), "chunks").await;
        assert_eq!(open(repo).await.unwrap().uri(), repo);

        let empty = dir.path().join("empty");
        let message = open(empty.to_str().unwrap()).await.unwrap_err().to_string();
        assert!(message.contains("found no Lance tables"), "{message}");
        assert!(message.contains("empty/data"), "{message}");
    }

    /// Reads a real Hub dataset when `JOUST_TEST_HF_DATASET` names one
    /// (such as `lance-format/laion-1m`); needs the network.
    #[tokio::test]
    async fn reads_a_hub_dataset() {
        let Ok(dataset) = std::env::var("JOUST_TEST_HF_DATASET") else {
            eprintln!("skipping: JOUST_TEST_HF_DATASET is not set");
            return;
        };
        let uri = dataset_uri(&dataset).unwrap();
        let db = Database::open(&uri).await.unwrap();
        assert!(db.read_only());
        assert!(db.uri().starts_with(&uri), "{}", db.uri());
        let catalog = db.sync_catalog().await.unwrap();
        let table = catalog.first().expect("the dataset has a table");
        assert!(table.num_rows > 0);
        let name = quote_ident(&table.name);
        let outcome = db
            .run_sql(&format!("SELECT * FROM {name} LIMIT 3"), 10)
            .await
            .unwrap();
        assert_eq!(outcome.result.map(|r| r.batch.num_rows()), Some(3));
        let message = db
            .run_sql(&format!("DROP TABLE {name}"), 10)
            .await
            .unwrap_err()
            .to_string();
        assert!(message.contains("read-only"), "{message}");
    }
}
