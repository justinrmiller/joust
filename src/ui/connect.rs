//! The Open dialog: a LanceDB directory on this machine, a Lance dataset on
//! the Hugging Face Hub, or a LanceDB Enterprise server.

use iced::widget::{
    Space, button, center, column, container, opaque, radio, row, scrollable, text, text_input,
};
use iced::{Alignment, Element, Fill, Font, Length};

use super::{BOLD, faint, heading, muted, section_label, tab, text_button, thin_scrollbar};
use crate::app::{App, Message};
use crate::db::hub;
use crate::enterprise::Check;
use crate::enterprise::dialog::{ConnectDialog, ConnectField, OpenTab};
use crate::enterprise::profiles::{
    API_KEY_ENV, AuthMethod, OIDC_CLIENT_SECRET_ENV, OIDC_TOKEN_ENV, OIDC_TOKEN_FILE_ENV, OidcFlow,
};
use crate::theme::{self, ButtonSize};

/// Widest the dialog grows.
const MAX_WIDTH: f32 = 900.0;
const PROFILE_LIST_WIDTH: f32 = 230.0;
const CHECK_LABEL_WIDTH: f32 = 120.0;

/// The dialog over the dimmed window.
pub fn overlay<'a>(app: &'a App, dialog: &'a ConnectDialog) -> Element<'a, Message> {
    opaque(
        center(card(app, dialog))
            .padding(24)
            .width(Fill)
            .height(Fill)
            .style(theme::backdrop),
    )
}

fn card<'a>(app: &'a App, dialog: &'a ConnectDialog) -> Element<'a, Message> {
    let open_tab = |label: &'static str, open_tab: OpenTab| {
        tab(
            label,
            dialog.tab == open_tab,
            Message::SelectOpenTab(open_tab),
        )
    };
    let header = row![
        heading("Open a database"),
        Space::new().width(Fill),
        button(text("×").size(18))
            .padding([0, 8])
            .on_press(Message::CloseConnectDialog)
            .style(theme::ghost_button),
    ]
    .align_y(Alignment::Center);
    let tabs = row![
        open_tab("Local folder", OpenTab::Local),
        open_tab("Hugging Face", OpenTab::HuggingFace),
        open_tab("LanceDB Enterprise", OpenTab::Enterprise),
    ]
    .spacing(4);

    let mut content = column![header, tabs].spacing(12);
    content = match dialog.tab {
        OpenTab::Local => content.push(local(app)),
        OpenTab::HuggingFace => content.push(hugging_face(app, dialog)),
        OpenTab::Enterprise => {
            let body = row![
                container(profile_list(dialog)).width(PROFILE_LIST_WIDTH),
                container(form(dialog)).width(Fill),
            ]
            .spacing(20);
            content
                .push(muted("Profiles come from the lancedb CLI. SQL runs on the server.").size(12))
                .push(body)
        }
    };
    if dialog.tab == OpenTab::Enterprise
        && let Some(checks) = &dialog.checks
    {
        content = content.push(checks_view(checks));
    }
    if let Some(error) = &dialog.error {
        content = content.push(
            container(
                text(error.as_str())
                    .size(12)
                    .wrapping(text::Wrapping::WordOrGlyph),
            )
            .padding([8, 12])
            .width(Fill)
            .style(theme::error_banner),
        );
    }
    content = content.push(match dialog.tab {
        OpenTab::Local => local_actions(app, Message::OpenDatabase),
        OpenTab::HuggingFace => local_actions(app, Message::OpenHubDataset),
        OpenTab::Enterprise => actions(dialog),
    });

    container(scrollable(content.padding(22)).direction(thin_scrollbar()))
        .max_width(MAX_WIDTH)
        .style(theme::dialog)
        .into()
}

/// A LanceDB directory: its path, a folder picker, the sample database and
/// recent folders.
fn local(app: &App) -> Element<'_, Message> {
    let idle = app.busy.is_none();
    let path = text_input("Path to a LanceDB directory…", &app.path_input)
        .on_input(Message::PathChanged)
        .on_submit(Message::OpenDatabase)
        .padding([6, 10])
        .size(13)
        .style(theme::input);
    let content = column![
        muted("A directory of Lance tables on this machine. SQL runs locally with DataFusion.")
            .size(12),
        row![
            path,
            text_button("Browse…", ButtonSize::Regular)
                .on_press_maybe(idle.then_some(Message::BrowseDatabase))
                .style(theme::secondary_button),
        ]
        .spacing(8)
        .align_y(Alignment::Center),
        row![
            text_button("Sample database", ButtonSize::Regular)
                .on_press_maybe(idle.then_some(Message::OpenSample))
                .style(theme::secondary_button),
            faint(
                "Creates (or recreates) a demo database: movies with posters, events, and (with \
                 ffmpeg) video trailers."
            )
            .size(11),
        ]
        .spacing(10)
        .align_y(Alignment::Center),
    ]
    .spacing(10);
    content.extend(recent(app, false)).into()
}

/// A Lance dataset on the Hugging Face Hub, and recent ones.
fn hugging_face<'a>(app: &'a App, dialog: &'a ConnectDialog) -> Element<'a, Message> {
    let dataset = text_input("lance-format/laion-1m", &dialog.hub_dataset)
        .on_input(|value| Message::ConnectEdit(ConnectField::HubDataset, value))
        .on_submit(Message::OpenHubDataset)
        .padding([6, 10])
        .size(13)
        .font(Font::MONOSPACE)
        .style(theme::input);
    column![
        muted(
            "A Lance dataset on the Hugging Face Hub, read over HTTPS as you query it. It opens \
             read-only."
        )
        .size(12),
        column![
            text("Dataset").size(12).font(BOLD),
            dataset,
            faint(
                "owner/name (with a folder after it if you like), an hf://datasets/… path or the \
                 dataset's huggingface.co address. joust opens the folder that holds the .lance \
                 tables: the one given, or else its data/ folder."
            )
            .size(11),
        ]
        .spacing(4),
        faint(
            "Gated and private datasets need $HF_TOKEN (or $HUGGINGFACE_TOKEN) set before joust \
             starts. Without a token, the Hub limits how many requests you can make."
        )
        .size(11),
    ]
    .spacing(10)
    .extend(recent(app, true))
    .into()
}

/// Recent local folders, or recent Hugging Face datasets, under a heading.
fn recent(app: &App, hub: bool) -> Vec<Element<'_, Message>> {
    let idle = app.busy.is_none();
    let recents: Vec<Element<'_, Message>> = app
        .settings
        .recent_databases
        .iter()
        .filter(|recent| hub::is_hub_uri(recent) == hub)
        .take(6)
        .map(|recent| {
            button(text(recent.as_str()).size(12).font(Font::MONOSPACE))
                .width(Fill)
                .padding([4, 8])
                .on_press_maybe(idle.then(|| Message::OpenRecent(recent.clone())))
                .style(theme::list_item(false))
                .into()
        })
        .collect();
    if recents.is_empty() {
        return recents;
    }
    [Space::new().height(4).into(), section_label("Recent")]
        .into_iter()
        .chain(recents)
        .collect()
}

/// The Local folder and Hugging Face tabs' buttons; `open` opens.
fn local_actions(app: &App, open: Message) -> Element<'_, Message> {
    let idle = app.busy.is_none();
    row![
        faint(app.busy.as_deref().unwrap_or_default()).size(12),
        Space::new().width(Fill),
        text_button("Cancel", ButtonSize::Regular)
            .on_press(Message::CloseConnectDialog)
            .style(theme::secondary_button),
        text_button("Open", ButtonSize::Regular)
            .on_press_maybe(idle.then_some(open))
            .style(theme::primary_button),
    ]
    .spacing(8)
    .align_y(Alignment::Center)
    .into()
}

fn profile_list(dialog: &ConnectDialog) -> Element<'_, Message> {
    let mut list = column![
        section_label("Profiles"),
        faint("~/.lancedb/config.toml")
            .size(11)
            .font(Font::MONOSPACE),
        Space::new().height(4),
    ]
    .spacing(3);
    for (name, profile) in &dialog.profiles.entries {
        let address = profile
            .http_server_url
            .as_deref()
            .unwrap_or("no REST address");
        let selected = dialog.selected.as_deref() == Some(name.as_str());
        list = list.push(
            button(
                // Addresses often have no hyphen or space to break at,
                // so they also break between characters to stay in the list.
                column![
                    text(name.as_str())
                        .size(13)
                        .font(BOLD)
                        .wrapping(text::Wrapping::WordOrGlyph),
                    faint(address)
                        .size(11)
                        .font(Font::MONOSPACE)
                        .wrapping(text::Wrapping::WordOrGlyph),
                ]
                .spacing(2),
            )
            .width(Fill)
            .padding([6, 8])
            .on_press(Message::ConnectProfile(name.clone()))
            .style(theme::list_item(selected)),
        );
    }
    if let Some(error) = &dialog.config_error {
        list = list.push(
            danger(error.as_str())
                .size(11)
                .wrapping(text::Wrapping::WordOrGlyph),
        );
    }
    list.into()
}

fn form(dialog: &ConnectDialog) -> Element<'_, Message> {
    let endpoints = row![
        field(
            "REST endpoint",
            "https://query.example.com",
            &dialog.rest_url,
            ConnectField::RestUrl,
            None
        ),
        field(
            "SQL endpoint (Flight SQL)",
            "REST port + 1",
            &dialog.sql_url,
            ConnectField::SqlUrl,
            Some("Leave empty to use the REST port + 1")
        ),
    ]
    .spacing(14);
    let place = row![
        field(
            "Database",
            "analytics",
            &dialog.database,
            ConnectField::Database,
            None
        ),
        field(
            "Default namespace",
            "public",
            &dialog.namespace,
            ConnectField::Namespace,
            Some("For unqualified table names; nested: team$reports")
        ),
    ]
    .spacing(14);

    let mut methods = row![].spacing(14);
    for method in offered_methods(dialog) {
        methods = methods.push(
            radio(
                method.to_string(),
                method,
                Some(dialog.auth),
                Message::ConnectAuth,
            )
            .size(14)
            .text_size(13),
        );
    }

    column![
        endpoints,
        place,
        section_label("Sign in"),
        methods.wrap(),
        sign_in_detail(dialog),
    ]
    .spacing(12)
    .into()
}

/// The sign-in methods to offer: profile sign-in only for a profile that
/// has an `[oidc]` table.
pub(crate) fn offered_methods(dialog: &ConnectDialog) -> Vec<AuthMethod> {
    AuthMethod::ALL
        .into_iter()
        .filter(|method| *method != AuthMethod::ProfileSignIn || dialog.has_profile_sign_in())
        .collect()
}

/// What the chosen sign-in method needs or will do.
fn sign_in_detail(dialog: &ConnectDialog) -> Element<'_, Message> {
    match dialog.auth {
        AuthMethod::Automatic => faint(format!(
            "Uses ${API_KEY_ENV}, ${OIDC_TOKEN_ENV} or ${OIDC_TOKEN_FILE_ENV} if set, then the \
             profile's credentials, then the local server key."
        ))
        .size(11)
        .into(),
        AuthMethod::ApiKey => column![
            text_input("sk_…", &dialog.api_key)
                .secure(true)
                .on_input(|value| Message::ConnectEdit(ConnectField::ApiKey, value))
                .padding([6, 10])
                .size(13)
                .style(theme::input),
            faint("Kept in memory for this session only; never saved.").size(11),
        ]
        .spacing(4)
        .into(),
        AuthMethod::TokenFile => text_input("/path/to/oidc-token", &dialog.token_file)
            .on_input(|value| Message::ConnectEdit(ConnectField::TokenFile, value))
            .padding([6, 10])
            .size(13)
            .font(Font::MONOSPACE)
            .style(theme::input)
            .into(),
        AuthMethod::ProfileSignIn => {
            let flow = dialog
                .profile()
                .and_then(|profile| profile.oidc.as_ref())
                .map(|oidc| oidc.flow);
            faint(match flow {
                Some(OidcFlow::AuthorizationCode) => {
                    "Opens your browser to sign in. The session is shared with `lancedb auth login`."
                        .to_string()
                }
                Some(OidcFlow::ClientCredentials) => format!(
                    "Signs in as a service account; the client secret comes from \
                     ${OIDC_CLIENT_SECRET_ENV} or the profile's client_secret_file."
                ),
                Some(OidcFlow::DeviceCode) | None => {
                    "Reuses a session from `lancedb auth login` (device codes need a terminal)."
                        .to_string()
                }
            })
            .size(11)
            .into()
        }
    }
}

fn field<'a>(
    label: &'a str,
    placeholder: &'a str,
    value: &'a str,
    field: ConnectField,
    hint: Option<&'a str>,
) -> Element<'a, Message> {
    let mut column = column![
        text(label).size(12).font(BOLD),
        text_input(placeholder, value)
            .on_input(move |value| Message::ConnectEdit(field, value))
            .padding([6, 10])
            .size(13)
            .font(Font::MONOSPACE)
            .style(theme::input),
    ]
    .spacing(4)
    .width(Fill);
    if let Some(hint) = hint {
        column = column.push(faint(hint).size(11));
    }
    column.into()
}

fn checks_view(checks: &[Check]) -> Element<'_, Message> {
    let mut list = column![text("Connection check").size(13).font(BOLD)].spacing(6);
    for check in checks {
        let mark = if check.ok {
            success("✓").size(13)
        } else {
            caution("!").size(13)
        };
        list = list.push(
            row![
                container(mark).width(16),
                text(check.label)
                    .size(12)
                    .font(BOLD)
                    .width(CHECK_LABEL_WIDTH),
                muted(check.detail.as_str())
                    .size(12)
                    .width(Fill)
                    .wrapping(text::Wrapping::WordOrGlyph),
            ]
            .spacing(6)
            .align_y(Alignment::Start),
        );
    }
    container(list)
        .padding([10, 12])
        .width(Fill)
        .style(theme::chrome_panel)
        .into()
}

fn actions(dialog: &ConnectDialog) -> Element<'_, Message> {
    let idle = dialog.working.is_none();
    row![
        faint(dialog.working.unwrap_or_default()).size(12),
        Space::new().width(Fill),
        text_button("Cancel", ButtonSize::Regular)
            .on_press(Message::CloseConnectDialog)
            .style(theme::secondary_button),
        text_button("Test connection", ButtonSize::Regular)
            .on_press_maybe(idle.then_some(Message::TestConnection))
            .style(theme::secondary_button),
        text_button("Connect", ButtonSize::Regular)
            .on_press_maybe(idle.then_some(Message::ConnectEnterprise))
            .style(theme::primary_button),
    ]
    .spacing(8)
    .align_y(Alignment::Center)
    .width(Length::Fill)
    .into()
}

fn success<'a>(content: &'a str) -> text::Text<'a> {
    text(content).style(theme::success_text)
}

fn caution<'a>(content: &'a str) -> text::Text<'a> {
    text(content).style(theme::warning_text)
}

fn danger<'a>(content: &'a str) -> text::Text<'a> {
    text(content).style(theme::danger_text)
}
