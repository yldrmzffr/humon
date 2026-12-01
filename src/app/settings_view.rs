//! The settings page, which is also the first-launch welcome.

use super::*;
use crate::settings::{Appearance, Settings};
use gpui_kit::component::checkbox::Checkbox;
use gpui_kit::component::{Selectable, Sizable};

/// A titled card holding one group of settings.
fn section(title: impl Into<SharedString>, border: Hsla, panel: Hsla) -> Div {
    div()
        .flex()
        .flex_col()
        .gap_3()
        .p_4()
        .rounded_lg()
        .border_1()
        .border_color(border)
        .bg(panel)
        .child(div().text_sm().font_weight(FontWeight::SEMIBOLD).child(title.into()))
}

fn hint(text: impl Into<SharedString>, muted: Hsla) -> Div {
    div().text_xs().text_color(muted).child(text.into())
}

impl Humon {
    pub(crate) fn render_settings(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme();
        let (border, muted, hover, active_bg, panel, accent) = (
            theme.border,
            theme.muted_foreground,
            theme.list_hover,
            theme.list_active,
            theme.sidebar,
            theme.primary,
        );

        let current = rust_i18n::locale().to_string();
        let mut languages = div().flex().flex_wrap().gap_2();
        for code in settings::languages() {
            let selected = code == current;
            let name = t!("_language_name", locale = &code).to_string();
            let pick = code.clone();
            languages = languages.child(
                div()
                    .id(SharedString::from(format!("lang-{code}")))
                    .flex()
                    .items_center()
                    .gap_2()
                    .min_w(px(150.))
                    .px_3()
                    .py_2()
                    .rounded_md()
                    .border_1()
                    .border_color(if selected { accent } else { border })
                    .cursor_pointer()
                    .when(selected, |d| d.bg(active_bg))
                    .hover(|s| s.bg(hover))
                    .child(div().flex_1().child(name))
                    .child(div().text_xs().text_color(muted).child(code))
                    .on_click(cx.listener(move |this, _, window, cx| {
                        this.set_language(&pick, window, cx);
                        cx.notify();
                    })),
            );
        }

        let picked = self.settings.appearance();
        let appearances = crate::ui::segmented("appearance")
            .children(Appearance::ALL.iter().map(|a| {
                let label = match a {
                    Appearance::System => t!("settings.appearance_system"),
                    Appearance::Light => t!("settings.appearance_light"),
                    Appearance::Dark => t!("settings.appearance_dark"),
                };
                Button::new(SharedString::from(format!("appearance-{a:?}")))
                    .label(label)
                    .selected(*a == picked)
            }))
            .on_click(cx.listener(|this, clicked: &Vec<usize>, window, cx| {
                if let Some(&ix) = clicked.first() {
                    this.settings.appearance = Some(Appearance::ALL[ix]);
                    this.save_settings();
                    show_appearance(Appearance::ALL[ix], window, cx);
                }
                cx.notify();
            }));
        let appearance = section(t!("settings.appearance"), border, panel).child(appearances);

        let chosen = self.settings.schema_sample();
        let samples = crate::ui::segmented("sample-size")
            .children(crate::schema::SAMPLE_SIZES.iter().map(|size| {
                Button::new(SharedString::from(format!("sample-{size}")))
                    .label(crate::tab::status::thousands(*size as u64))
                    .selected(*size == chosen)
            }))
            .on_click(cx.listener(|this, clicked: &Vec<usize>, _, cx| {
                if let Some(&ix) = clicked.first() {
                    this.settings.schema_sample = Some(crate::schema::SAMPLE_SIZES[ix]);
                    this.save_settings();
                }
                cx.notify();
            }));

        let header = div()
            .flex()
            .items_center()
            .child(
                div()
                    .flex_1()
                    .text_xl()
                    .font_weight(FontWeight::SEMIBOLD)
                    .child(t!("settings.title").to_string()),
            )
            .child(
                Button::new("settings-close")
                    .small()
                    .label(t!("settings.close"))
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.close_settings();
                        cx.notify();
                    })),
            );

        let welcome = div()
            .flex()
            .flex_col()
            .gap_1()
            .p_4()
            .rounded_lg()
            .border_1()
            .border_color(accent)
            .child(
                div()
                    .text_lg()
                    .font_weight(FontWeight::SEMIBOLD)
                    .child(t!("settings.welcome_title").to_string()),
            )
            .child(
                div()
                    .text_sm()
                    .text_color(muted)
                    .child(t!("settings.welcome").to_string()),
            );

        let language = section(t!("settings.language"), border, panel)
            .child(languages)
            .child(hint(t!("settings.contribute"), muted));

        let suggestions = section(t!("settings.schema"), border, panel)
            .child(div().text_sm().child(t!("settings.schema_sample").to_string()))
            .child(samples)
            .child(hint(t!("settings.schema_hint"), muted))
            .child(
                Checkbox::new("discover-schema")
                    .label(t!("settings.discover").to_string())
                    .checked(self.settings.discover_schema())
                    .on_click(cx.listener(|this, checked: &bool, _, cx| {
                        this.settings.discover_schema = Some(*checked);
                        this.save_settings();
                        cx.notify();
                    })),
            )
            .child(hint(t!("settings.discover_hint"), muted));

        let check = |id: &'static str, label: String, on: bool, set: fn(&mut Settings, bool)| {
            Checkbox::new(id)
                .label(label)
                .checked(on)
                .on_click(cx.listener(move |this, checked: &bool, _, cx| {
                    set(&mut this.settings, *checked);
                    this.save_settings();
                    cx.notify();
                }))
        };
        let tabs = section(t!("settings.tabs"), border, panel)
            .child(check(
                "restore-session",
                t!("settings.restore").to_string(),
                self.settings.restore_session(),
                |s, on| {
                    s.restore_session = Some(on);
                    if !on {
                        // Nothing is kept once this is off, not even the last session.
                        let _ = std::fs::remove_file(crate::session::Session::default_path());
                    }
                },
            ))
            .child(hint(t!("settings.restore_hint"), muted))
            .child(check(
                "session-scripts",
                t!("settings.scripts").to_string(),
                self.settings.session_scripts(),
                |s, on| s.session_scripts = Some(on),
            ))
            .child(hint(t!("settings.scripts_hint"), muted));
        let editor = section(t!("settings.editor"), border, panel)
            .child(check(
                "suggestions",
                t!("settings.suggestions").to_string(),
                self.settings.suggestions(),
                |s, on| s.suggestions = Some(on),
            ))
            .child(check(
                "warnings",
                t!("settings.warnings").to_string(),
                self.settings.warnings(),
                |s, on| s.warnings = Some(on),
            ));

        let updates = section(t!("settings.updates"), border, panel).child(
            Checkbox::new("check-updates")
                .label(t!("settings.check_updates").to_string())
                .checked(self.settings.check_updates())
                .on_click(cx.listener(|this, checked: &bool, _, cx| {
                    this.settings.check_updates = Some(*checked);
                    this.save_settings();
                    cx.notify();
                })),
        );

        let mut thanks = section(t!("settings.thanks"), border, panel);
        for (i, (name, url)) in crate::version::THANKS.iter().enumerate() {
            thanks = thanks.child(
                div()
                    .id(SharedString::from(format!("thanks-{i}")))
                    .text_sm()
                    .text_color(accent)
                    .cursor_pointer()
                    .hover(|s| s.underline())
                    .child(name.to_string())
                    .on_click(move |_, _, cx| cx.open_url(url)),
            );
        }

        let footer = div()
            .flex()
            .items_center()
            .gap_2()
            .child(hint(t!("settings.version", version = crate::version::VERSION), muted))
            .child(
                div()
                    .id("settings-repo")
                    .text_xs()
                    .text_color(accent)
                    .cursor_pointer()
                    .hover(|s| s.underline())
                    .child(t!("settings.github").to_string())
                    .on_click(|_, _, cx| cx.open_url(crate::version::REPO_URL)),
            )
            .child(div().flex_1())
            .when(self.welcome, |d| {
                d.child(
                    Button::new("welcome-continue")
                        .small()
                        .primary()
                        .label(t!("settings.continue"))
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.close_settings();
                            cx.notify();
                        })),
                )
            });

        // Stays put while the settings scroll, so Close is always in reach.
        let header = div()
            .flex()
            .justify_center()
            .px_6()
            .py_3()
            .border_b_1()
            .border_color(border)
            .child(div().w_full().max_w(px(560.)).child(header));

        div().flex_1().min_h_0().flex().flex_col().child(header).child(
            div().id("settings-page").flex_1().min_h_0().overflow_y_scroll().child(
                div().flex().justify_center().px_6().py_6().child(
                    div()
                        .w_full()
                        .max_w(px(560.))
                        .flex()
                        .flex_col()
                        .gap_4()
                        .when(self.welcome, |d| d.child(welcome))
                        .child(appearance)
                        .child(language)
                        .child(tabs)
                        .child(editor)
                        .child(suggestions)
                        .child(updates)
                        .child(thanks)
                        .child(footer),
                ),
            ),
        )
    }
}
