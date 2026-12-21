// Made by Nordan
use super::*;
use iced::{
    Alignment::Center,
    Border, Color, Fill, Font, Length, color,
    widget::{Space, button, column, container, image, row, text, tooltip},
};

pub const MONO: Font = Font::with_name("JetBrainsMono Nerd Font");
const BOLD: Font = Font {
    weight: iced::font::Weight::Semibold,
    ..MONO
};
const BLUE: Color = color!(0x2453A6);
const DARK_ACCENT: Color = color!(0x3475DA);

#[derive(Clone, Copy)]
struct Palette {
    base: Color,
    panel: Color,
    ink: Color,
    dim: Color,
    edge: Color,
    focus: Color,
    button: Color,
    hover: Color,
    disabled: Color,
    muted: Color,
    tick: Color,
    event: Color,
    error: Color,
}

const GRAPHITE: Palette = Palette {
    base: color!(0x202226),
    panel: color!(0x16181C),
    ink: color!(0xF5F6F8),
    dim: color!(0xB8BFCA),
    edge: color!(0x41454D),
    focus: color!(0x9CC2FF),
    button: color!(0x303339),
    hover: color!(0x41464F),
    disabled: color!(0x282B30),
    muted: color!(0x969DA9),
    tick: color!(0x515661),
    event: color!(0x7198DB),
    error: color!(0xFFABA7),
};
const PAPER: Palette = Palette {
    base: color!(0xF3F4F7),
    panel: Color::WHITE,
    ink: color!(0x171C26),
    dim: color!(0x495361),
    edge: color!(0xC6CCD6),
    focus: BLUE,
    button: Color::WHITE,
    hover: color!(0xE2E9F6),
    disabled: color!(0xE9ECF1),
    muted: color!(0x68707E),
    tick: color!(0xB6BFCE),
    event: color!(0x6184C1),
    error: color!(0xA12327),
};

fn short(s: &str, max: usize) -> String {
    if s.chars().count() > max {
        format!("{}…", s.chars().take(max - 1).collect::<String>())
    } else {
        s.to_owned()
    }
}

impl App {
    fn palette(&self) -> Palette {
        if self.prefs.dark { GRAPHITE } else { PAPER }
    }

    fn control<'a>(
        &self,
        c: Control,
        label: &'a str,
        hint: &str,
        width: impl Into<Length>,
    ) -> Element<'a, Message> {
        let colors = self.palette();
        let enabled = self.enabled(c);
        let primary = matches!(c, Control::Record | Control::Stop | Control::Click);
        if hint.len() > 7 {
            let item = column![
                text(label).font(BOLD).size(13),
                text(hint.to_owned()).size(11)
            ]
            .align_x(Center);
            return self.action_button(c, item.into(), width, true);
        }
        let mut content = row![text(label).font(BOLD).size(14)].align_y(Center);
        if !hint.is_empty() {
            content = content.push(Space::new().width(Fill)).push(
                text(hint.to_owned())
                    .size(12)
                    .font(MONO)
                    .color(if !enabled {
                        colors.muted
                    } else if primary {
                        Color::WHITE
                    } else {
                        colors.dim
                    }),
            );
        }
        self.action_button(c, content.into(), width, !hint.is_empty())
    }

    fn icon_button<'a>(
        &self,
        c: Control,
        icon: &image::Handle,
        description: &'a str,
    ) -> Element<'a, Message> {
        let colors = self.palette();
        let glyph = image(icon.clone())
            .width(16)
            .height(16)
            .opacity(if self.enabled(c) { 1.0_f32 } else { 0.5 });
        tooltip(
            self.action_button(c, glyph.into(), 30, false),
            text(description).size(12),
            tooltip::Position::Bottom,
        )
        .gap(5)
        .padding(7)
        .delay(Duration::from_millis(350))
        .snap_within_viewport(true)
        .style(move |_| container::Style {
            background: Some(colors.button.into()),
            text_color: Some(colors.ink),
            border: Border {
                color: colors.edge,
                width: 1.0,
                radius: 6.into(),
            },
            ..Default::default()
        })
        .into()
    }

    fn action_button<'a>(
        &self,
        c: Control,
        content: Element<'a, Message>,
        width: impl Into<Length>,
        transport: bool,
    ) -> Element<'a, Message> {
        let colors = self.palette();
        let focused = self.tab_navigation && self.focus == Some(c);
        let primary = matches!(c, Control::Apply | Control::Allow | Control::Release | Control::Click)
            || matches!(c, Control::Bind(b) if self.editor.as_ref().and_then(|e| e.capture) == Some(b))
            || (c == Control::Midi && self.pads.output.is_some())
            || matches!(c, Control::Stop | Control::Discard | Control::Assign)
            || (c == Control::Learn && self.pads.pending.is_none())
            || (c == Control::Record && self.session.is_none());
        let enabled = self.enabled(c);
        button(container(content).center_x(Fill).center_y(Fill))
            .padding([0, if transport { 12 } else { 0 }])
            .height(if transport { 40 } else { 30 })
            .width(width)
            .on_press_maybe(enabled.then_some(Message::Press(c)))
            .style(move |_, status| {
                use button::Status::*;
                let bg = match (primary, status) {
                    (_, Disabled) => colors.disabled,
                    (true, Hovered) => color!(0x2B63C3),
                    (true, Pressed) => color!(0x1B458F),
                    (true, _) => BLUE,
                    (_, Hovered) => colors.hover,
                    (_, Pressed) => colors.panel,
                    _ => colors.button,
                };
                button::Style {
                    background: Some(bg.into()),
                    text_color: if !enabled {
                        colors.muted
                    } else if primary {
                        Color::WHITE
                    } else {
                        colors.ink
                    },
                    border: Border {
                        color: if focused {
                            colors.focus
                        } else if primary && enabled {
                            color!(0x4574C5)
                        } else {
                            colors.edge
                        },
                        width: if focused { 2.0 } else { 1.0 },
                        radius: 8.into(),
                    },
                    ..Default::default()
                }
            })
            .into()
    }

    fn stepper(
        &self,
        label: &'static str,
        value: String,
        less: Control,
        more: Control,
    ) -> Element<'static, Message> {
        row![
            text(label).size(13).color(self.palette().dim),
            Space::new().width(Fill),
            self.control(less, "−", "", 30),
            text(value).size(14).font(BOLD).width(54).align_x(Center),
            self.control(more, "+", "", 30),
        ]
        .width(Fill)
        .align_y(Center)
        .into()
    }
}

pub fn view(app: &App) -> Element<'_, Message> {
    use Control::*;
    let colors = app.palette();
    let toolbar = if app.prefs.dark {
        &app.icons.dark
    } else {
        &app.icons.light
    };
    if let Some(editor) = &app.editor {
        return settings_panel(app, editor, toolbar);
    }
    if app.clicker_open && app.confirm.is_none() {
        return clicker_panel(app, toolbar);
    }
    let record = app.prefs.key(Binding::Record).to_string();
    let play = app.prefs.key(Binding::Play).to_string();
    let stop = app.prefs.key(Binding::Stop).to_string();
    let header = row![
        image(&app.icons.logo).width(32).height(32),
        text("TaskCraft").font(BOLD).size(19),
        match app.updates {
            updates::Status::InstallFailed if app.prefs.check_updates => {
                app.control(Release, "Retry", "", 60)
            }
            updates::Status::Downloading => text("Updating").size(12).color(colors.focus).into(),
            updates::Status::Available(_) | updates::Status::Ready(_) => {
                text("Pending").size(12).color(colors.dim).into()
            }
            _ => Space::new().into(),
        },
        Space::new().width(Fill),
        app.icon_button(
            Open,
            &toolbar.open,
            if app.pads.visible {
                "Open MIDI set"
            } else {
                "Open macro"
            }
        ),
        app.icon_button(
            Save,
            &toolbar.save,
            if app.pads.visible {
                "Save MIDI set"
            } else {
                "Save macro"
            }
        ),
        (!app.pads.visible).then(|| app.icon_button(Clear, &toolbar.clear, "Clear current macro")),
        (!app.pads.visible).then(|| app.icon_button(Clicker, &toolbar.clicker, "Auto clicker")),
        if app.pads.visible {
            app.icon_button(Midi, &toolbar.back, "Back to recorder (Esc)")
        } else {
            let label = if app.pads.output.is_some() { "Manage MIDI pads" } else { "MIDI pads" };
            app.icon_button(Midi, &toolbar.midi, label)
        },
        app.icon_button(Settings, &toolbar.settings, "Settings"),
    ]
    .spacing(6)
    .align_y(Center);

    let pad = app.playing_pad.and_then(|i| app.pads.bindings.get(i));
    let tape = pad.map_or(&app.tape, |b| &b.tape);
    let mut label = short(&app.name, 24);
    let mut ms = tape.duration_ms;
    let mut count = tape.events.len();
    let busy = [Binding::Record, Binding::Play, Binding::Clicker]
        .into_iter()
        .filter(|&b| matches!(app.keys[b as usize], Some(Err(()))))
        .map(|b| app.prefs.key(b).to_string())
        .collect::<Vec<_>>();
    let mut hint = if !busy.is_empty() && !app.error {
        format!(
            "Global shortcut unavailable ({}). Change it in Settings.",
            busy.join(", ")
        )
    } else {
        short(&app.notice, 94)
    };
    let mut fraction = 0.0;
    if let Some(s) = &app.session {
        let p = &s.progress;
        ms = p.elapsed.load(Relaxed);
        if s.recording {
            count = p.count.load(Relaxed) as usize;
        }
        if !p.ready.load(Relaxed) && s.countdown {
            let time = 3u64.saturating_sub(s.started.elapsed().as_secs()).max(1);
            label = format!("Recording in {time}…");
            hint = format!("Switch to the target window. Press {stop} to cancel.");
        } else if s.recording {
            label = "Recording".into();
            hint = format!("Press {stop} to stop. Avoid typing passwords.");
        } else {
            label = pad.map_or_else(
                || format!("Playing  /  Pass {}", p.pass.load(Relaxed)),
                |b| format!("MIDI  {}", b.pad),
            );
            hint = format!("Press {stop} to stop playback in any window.");
            fraction = ms as f32 / tape.duration_ms.max(1) as f32;
        }
    }
    let timer = format!(
        "{:02}:{:02}.{:01}",
        ms / 60000,
        (ms / 1000) % 60,
        (ms / 100) % 10
    );
    let mut timeline = iced::widget::Row::new()
        .spacing(3)
        .height(16)
        .align_y(Center);
    let mut previous = 0;
    for i in 0..76 {
        let active = (i as f32) < fraction * 76.0;
        let h = if tape.events.is_empty() || app.session.as_ref().is_some_and(|s| s.recording) {
            if i % 5 == 0 { 10 } else { 5 }
        } else {
            let end = (i + 1) * (u64::from(tape.duration_ms) + 1);
            let next = tape.events.partition_point(|(ms, _)| u64::from(*ms) * 76 < end);
            let amount = next - previous;
            previous = next;
            if amount == 0 {
                4
            } else {
                8 + (amount.ilog2() * 2).min(8)
            }
        };
        let tint = if active {
            colors.focus
        } else if h > 5 && count > 0 {
            colors.event
        } else {
            colors.tick
        };
        timeline = timeline.push(container(Space::new()).width(Fill).height(h as f32).style(
            move |_| container::Style {
                background: Some(tint.into()),
                border: Border::default().rounded(2),
                ..Default::default()
            },
        ));
    }
    let display = container(
        column![
            row![
                column![
                    text(label).font(BOLD).size(14),
                    text(if count == 1 {
                        "1 event".into()
                    } else {
                        format!("{count} events")
                    })
                    .color(colors.dim)
                    .size(12)
                ]
                .spacing(2),
                Space::new().width(Fill),
                text(timer).font(MONO).size(28),
            ]
            .align_y(Center),
            timeline,
        ]
        .spacing(8),
    )
    .padding([10, 14])
    .width(Fill)
    .style(move |_| container::Style {
        background: Some(colors.panel.into()),
        border: Border {
            color: colors.edge,
            width: 1.0,
            radius: 12.into(),
        },
        ..Default::default()
    });
    let transport = row![
        app.control(Record, "Record", &record, Fill),
        app.control(Play, "Play", &play, Fill),
        app.control(Stop, "Stop", &stop, Fill),
    ]
    .spacing(8);
    let repeats = REPEATS[app.repeats];
    let settings = row![
        app.stepper("Speed", format!("{}%", SPEEDS[app.speed]), Slower, Faster),
        app.stepper(
            "Repeat",
            if repeats == 0 {
                "Loop".into()
            } else {
                format!("{repeats}×")
            },
            Fewer,
            More
        ),
    ]
    .spacing(28);
    let mut body = column![header].spacing(10);
    if !app.pads.visible || app.confirm.is_some() {
        body = body.push(display);
    }
    if app.confirm.is_some() {
        body = body
            .push(
                text(
                    if app.pads.dirty && (app.pads.visible || app.confirm == Some(Close)) {
                        "Discard unsaved changes?"
                    } else {
                        "Discard the unsaved recording?"
                    },
                )
                .size(17)
                .font(BOLD),
            )
            .push(
                row![
                    app.control(Cancel, "Cancel", "", 100),
                    app.control(Discard, "Discard", "", 100)
                ]
                .spacing(8),
            );
    } else if app.pads.visible {
        body = body.push(pad_panel(app));
    } else {
        body = body.push(transport).push(settings);
        if !hint.is_empty() {
            body = body.push(text(hint).size(12).color(if app.error || !busy.is_empty() {
                colors.error
            } else {
                colors.dim
            }));
        }
    }
    container(body)
        .padding(16)
        .width(Fill)
        .height(Fill)
        .style(move |_| container::Style {
            background: Some(colors.base.into()),
            text_color: Some(colors.ink),
            ..Default::default()
        })
        .into()
}

fn clicker_panel<'a>(app: &'a App, toolbar: &icons::Toolbar) -> Element<'a, Message> {
    use Control::*;
    use iced::widget::slider;
    let c = app.palette();
    let options = app.prefs.clicker;
    let stop = app.prefs.key(Binding::Stop).to_string();
    let trigger = options.trigger.to_string();
    let header = row![
        image(&toolbar.clicker).width(20).height(20),
        text("Auto clicker").font(BOLD).size(19),
        Space::new().width(Fill),
        app.icon_button(Clicker, &toolbar.back, "Back to recorder (Esc)"),
        app.icon_button(Settings, &toolbar.settings, "Change shortcuts"),
    ]
    .align_y(Center)
    .spacing(8);
    let panel = |content: Element<'a, Message>| {
        container(content).width(Fill).height(Fill).padding(16).style(move |_| container::Style {
            background: Some(c.base.into()),
            text_color: Some(c.ink),
            ..Default::default()
        }).into()
    };
    if app.picking_input {
        return panel(column![
            Space::new().height(Fill),
            image(&toolbar.clicker).width(24).height(24),
            text("Press a key or click a mouse button").size(17).font(BOLD),
            text(if app.error { &app.notice } else { "Press Esc to cancel." })
                .size(13).color(if app.error { c.error } else { c.dim }),
            Space::new().height(Fill),
        ].spacing(12).align_x(Center).width(Fill).into());
    }
    let rate = format!("{}/s", options.rate);
    let limit = if options.limit == 0 { "Loop".into() } else { options.limit.to_string() };
    let target = options.target.to_string();
    let mode = if options.double { "Double" } else { "Single" };
    let busy = matches!(app.keys[Binding::Clicker as usize], Some(Err(())));
    let frame = move |_: &iced::Theme| container::Style {
        background: Some(c.panel.into()),
        border: Border { color: c.edge, width: 1., radius: 10.into() },
        ..Default::default()
    };
    if let Some(session) = &app.session {
        let count = session.progress.count.load(Relaxed);
        let status = if session.progress.stop.load(Relaxed) {
            "Stopping…".into()
        } else if !session.progress.ready.load(Relaxed) {
            let seconds = u64::from(options.delay).saturating_sub(session.started.elapsed().as_secs());
            if seconds == 0 { "Starting…".into() } else { format!("Starting in {seconds} s") }
        } else {
            format!("Running at {rate}")
        };
        let count = if options.limit == 0 { count.to_string() } else { format!("{count} / {limit}") };
        return panel(column![
            header,
            container(column![
                text(format!("{target}  /  {mode}")).size(15).font(BOLD),
                text(count).size(28).font(BOLD),
                text(status).size(13).color(c.dim),
            ].spacing(6).align_x(Center)).center_x(Fill).center_y(Fill).style(frame),
            text(if busy {
                format!("Press {stop} to stop.")
            } else {
                format!("Press {trigger} or {stop} to stop.")
            }).size(13).color(c.dim),
            app.control(Stop, "Stop", &stop, 138),
        ].spacing(12).into());
    }
    let focused = app.tab_navigation && app.focus == Some(ClickRate);
    let accent = if app.prefs.dark { DARK_ACCENT } else { BLUE };
    let speed = slider(1..=clicker::MAX_RATE, options.rate, Message::Rate)
        .height(26)
        .on_release(Message::SaveRate)
        .style(move |theme, status| {
            let mut style = slider::default(theme, status).with_circular_handle(8.);
            style.rail.backgrounds = (accent.into(), c.tick.into());
            style.rail.width = 5.;
            style.rail.border = Border::default().rounded(3);
            style.handle.background = accent.into();
            style.handle.border_color = if focused { c.ink } else { c.event };
            style.handle.border_width = if focused || status != slider::Status::Active { 2. } else { 0. };
            style
        });
    let controls = column![
        row![
            text("Input").size(13),
            Space::new().width(Fill),
            app.action_button(PickInput, text(target).font(BOLD).size(13).into(), 152, false),
            app.action_button(ClickMode, text(mode).font(BOLD).size(13).into(), 100, false),
        ].spacing(8).align_y(Center),
        row![
            text("Speed").size(13),
            speed,
            text(rate).size(13).font(BOLD).width(56).align_x(iced::Alignment::End),
        ].spacing(12).align_y(Center),
    ].spacing(8);
    let delay = if options.delay == 0 { "Off".into() } else { format!("{} s", options.delay) };
    let hint = if app.error {
        short(&app.notice, 100)
    } else if busy {
        format!("{trigger} is in use. Change it in Settings.")
    } else {
        app.notice.clone()
    };
    panel(column![
        header,
        container(controls).width(Fill).padding([10, 12]).style(frame),
        row![
            app.stepper("Repeat", limit, LessClicks, MoreClicks),
            row![
                text("Start delay").size(13).color(c.dim),
                Space::new().width(Fill),
                app.action_button(ClickDelay, text(delay).font(BOLD).size(13).into(), 84, false),
            ].width(Fill).align_y(Center),
        ].spacing(24),
        container(text(hint).size(12).color(if busy || app.error { c.error } else { c.dim })).center_y(Fill),
        app.control(Click, "Start", &trigger, Fill),
    ].spacing(10).into())
}

fn theme_slider<'a>(app: &App, editor: &Editor, toolbar: &icons::Toolbar) -> Element<'a, Message> {
    use crate::theme_slider::WIDTH;
    use iced::widget::{slider, stack};
    let c = app.palette();
    let focused = app.tab_navigation && matches!(app.focus, Some(Control::Theme(_)));
    let dark = app.prefs.dark;
    let label = |icon: &image::Handle, title: &'static str| {
        container(
            row![
                image(icon.clone()).width(16).height(16),
                text(title).size(13).font(BOLD)
            ]
            .spacing(7)
            .align_y(Center),
        )
        .center_x(Fill)
        .center_y(30)
    };
    let track = slider(
        0..=WIDTH,
        (editor.theme.position * 2.0).round() as u16,
        Message::Slide,
    )
    .height(30)
    .on_release(Message::Settle)
    .style(move |_, status| {
        let mut style = slider::default(&iced::Theme::Dark, status);
        let fill = if dark { BLUE } else { color!(0xD5E4FF) };
        let edge = if dark {
            color!(0x4574C5)
        } else {
            color!(0x7198DB)
        };
        style.rail.width = 30.0;
        style.rail.backgrounds = (c.panel.into(), c.panel.into());
        style.rail.border = Border {
            color: c.edge,
            width: 1.0,
            radius: 8.into(),
        };
        style.handle.shape = slider::HandleShape::Rectangle {
            width: WIDTH / 2,
            border_radius: 8.into(),
        };
        style.handle.background = fill.into();
        style.handle.border_color = if focused || status != slider::Status::Active {
            c.focus
        } else {
            edge
        };
        style.handle.border_width = if focused || status == slider::Status::Dragged {
            2.0
        } else {
            1.0
        };
        style
    });
    stack![
        track,
        row![label(&toolbar.moon, "Dark"), label(&toolbar.sun, "Light")].height(30),
    ]
    .width(Fill)
    .height(30)
    .into()
}

// Extend switch hit areas into the gutters without moving the labels or tracks.
const SWITCH_INSET: u16 = 6;

fn switch(
    app: &App,
    editor: &Editor,
    action: Control,
    label: &'static str,
    hint: &'static str,
) -> Element<'static, Message> {
    let c = app.palette();
    let focused = app.tab_navigation && app.focus == Some(action);
    let t = editor.switch_position(action);
    let off = if app.prefs.dark { color!(0x707784) } else { color!(0x778292) };
    let on = if app.prefs.dark { DARK_ACCENT } else { BLUE };
    let fill = Color::from_rgb(
        off.r + (on.r - off.r) * t,
        off.g + (on.g - off.g) * t,
        off.b + (on.b - off.b) * t,
    );
    let pill = |color| container::Style {
        background: Some(iced::Background::Color(color)),
        border: Border::default().rounded(10),
        ..Default::default()
    };
    let knob = container(Space::new()).width(14).height(14).style(move |_| pill(Color::WHITE));
    let track = container(knob)
        .width(34)
        .height(18)
        .padding(iced::Padding::new(2.).left(2. + t * 16.))
        .style(move |_| pill(fill));
    button(
        row![
            text(label).size(13),
            Space::new().width(Fill),
            text(hint).size(11).color(c.dim),
            track,
        ]
        .spacing(4)
        .align_y(Center)
        .height(Fill),
    )
    .width(Fill)
    .height(26)
    .padding([0, SWITCH_INSET])
    .style(move |_, status| button::Style {
        text_color: c.ink,
        background: match status {
            button::Status::Hovered => Some(c.button.into()),
            button::Status::Pressed => Some(c.hover.into()),
            _ => None,
        },
        border: Border {
            color: c.focus,
            width: if focused { 1.5 } else { 0. },
            radius: 5.into(),
        },
        ..Default::default()
    })
    .on_press(Message::Press(action))
    .into()
}

fn settings_panel<'a>(
    app: &'a App,
    editor: &Editor,
    toolbar: &icons::Toolbar,
) -> Element<'a, Message> {
    use Control::*;
    let c = app.palette();
    if editor.consent {
        let prompt = column![
            text("Install updates automatically?").size(19).font(BOLD),
            text("TaskCraft will check GitHub when you save and each time it starts.").size(14),
            text("It will install new versions and restart when recording or playback stops and all changes are saved.").size(13).color(c.dim),
            Space::new().height(Fill),
            row![
                Space::new().width(Fill),
                app.control(Cancel, "Keep off", "", 100),
                app.control(Allow, "Allow", "", 82),
            ].spacing(8),
        ].spacing(16);
        return container(prompt)
            .padding(22)
            .width(Fill)
            .height(Fill)
            .style(move |_| container::Style {
                background: Some(c.base.into()),
                text_color: Some(c.ink),
                ..Default::default()
            })
            .into();
    }
    let field = |binding: Binding| {
        let listening = editor.capture == Some(binding);
        let value = if listening {
            "Press keys".into()
        } else {
            app.prefs.key(binding).to_string()
        };
        column![
            text(binding.label()).size(13),
            app.action_button(
                Bind(binding),
                text(value).size(12).font(BOLD).into(),
                Fill,
                false
            ),
        ]
        .width(Fill)
        .spacing(5)
        .align_x(Center)
    };
    let status = match &app.updates {
        _ if !app.prefs.check_updates => "",
        updates::Status::Off => "",
        updates::Status::Checking => "Checking",
        updates::Status::Current => "Current",
        updates::Status::Available(_) | updates::Status::Ready(_) => "Pending",
        updates::Status::Downloading => "Updating",
        updates::Status::Failed | updates::Status::InstallFailed => "Failed",
    };
    let source = match app.prefs.source {
        settings::InputSource::Both => "Both",
        settings::InputSource::Keyboard => "Keyboard",
        settings::InputSource::Mouse => "Mouse",
    };
    let heading: Element<'_, Message> = if app.error {
        text(short(&app.notice, 54)).size(12).color(c.error).into()
    } else if editor.capture == Some(Binding::Clicker) {
        text("Press a shortcut, middle button or side button.").size(13).into()
    } else {
        row![
            image(&toolbar.settings).width(18).height(18),
            text("Settings").font(BOLD).size(19),
        ]
        .spacing(8)
        .align_y(Center)
        .into()
    };
    let inset = [0, SWITCH_INSET];
    let option_gap = u32::from(16 - 2 * SWITCH_INSET);
    let body = column![
        row![
            container(heading).width(Fill),
            text(env!("CARGO_PKG_VERSION")).size(12).color(c.dim),
        ]
        .padding(inset)
        .align_y(Center),
        row![
            row![
                text("Capture").size(13),
                Space::new().width(Fill),
                app.action_button(Source, text(source).size(13).font(BOLD).into(), 116, false),
            ].width(Fill).padding(inset).align_y(Center),
            container(theme_slider(app, editor, toolbar)).width(Fill).padding(inset),
        ]
        .align_y(Center)
        .spacing(option_gap),
        row![
            switch(app, editor, RecordDelay, "Record delay", "3 s"),
            switch(app, editor, Sounds, "Sounds", ""),
        ]
        .spacing(option_gap),
        row![
            switch(app, editor, Updates, "Auto-update", status),
            switch(app, editor, AutoTrim, "Auto trim", ""),
        ]
        .align_y(Center)
        .spacing(option_gap),
        container(container(Space::new()).height(1).width(Fill).style(move |_| container::Style {
            background: Some(c.edge.into()),
            ..Default::default()
        })).padding(inset),
        row![
            field(Binding::Record),
            field(Binding::Play),
            field(Binding::Stop),
            field(Binding::Clicker),
        ]
            .padding(inset)
            .spacing(8),
        Space::new().height(Fill),
    ];
    let body = body
        .push(
            row![
                app.control(Defaults, "Reset defaults", "", 136),
                Space::new().width(Fill),
                app.control(Cancel, "Cancel", "", 82),
                app.control(Apply, "Save", "", 82)
            ]
            .padding(inset)
            .spacing(8),
        )
        .spacing(10);
    container(body)
        .padding([11, 16 - SWITCH_INSET])
        .width(Fill)
        .height(Fill)
        .style(move |_| container::Style {
            background: Some(c.base.into()),
            text_color: Some(c.ink),
            ..Default::default()
        })
        .into()
}

fn pad_panel(app: &App) -> Element<'_, Message> {
    use Control::*;
    let p = &app.pads;
    let c = app.palette();
    let port = if p.scanning {
        "Searching…"
    } else {
        p.ports
            .get(p.port)
            .map_or("No MIDI input", |item| item.0.as_str())
    };
    let current = p.bindings.get(p.selected);
    let replace = p
        .pending
        .is_some_and(|pad| p.bindings.iter().any(|b| b.pad == pad));
    let name = current.map_or_else(
        || "No pads assigned".into(),
        |b| format!("{}   {}", b.pad, short(&b.name, 21)),
    );
    let hint = if !app.notice.is_empty() {
        Some(short(&app.notice, 98))
    } else if p.learning {
        Some("Press a pad.".into())
    } else if p.connected() && app.tape.events.is_empty() {
        Some("Open or record a macro to use Learn.".into())
    } else {
        None
    };
    let display = container(
        column![
            row![
                text(if p.dirty { "MIDI pads *" } else { "MIDI pads" })
                    .size(14)
                    .font(BOLD),
                Space::new().width(Fill),
                current.map(|_| text(format!("{}/{}", p.selected + 1, p.bindings.len()))
                    .size(13).color(c.dim))
            ]
            .align_y(Center),
            text(name).size(13),
        ]
        .spacing(5),
    )
    .padding([9, 12])
    .width(Fill)
    .style(move |_| container::Style {
        background: Some(c.panel.into()),
        border: Border {
            color: c.edge,
            width: 1.,
            radius: 9.into(),
        },
        ..Default::default()
    });
    column![
        row![
            text(short(port, 21)).font(BOLD).size(13),
            Space::new().width(Fill),
            app.control(NextPort, "Next", "", 48),
            app.control(Scan, "Refresh", "", 70),
            app.control(
                Connect,
                if p.connected() {
                    "Disconnect"
                } else {
                    "Connect"
                },
                "",
                96
            )
        ]
        .spacing(6)
        .align_y(Center),
        display,
        row![
            app.control(PreviousPad, "<", "", 32),
            app.control(NextPad, ">", "", 32),
            app.control(Remove, "Remove", "", 70),
            app.control(Undo, "Undo", "", 52),
            Space::new().width(Fill),
            app.control(
                Learn,
                if p.learning || p.pending.is_some() {
                    "Cancel"
                } else {
                    "Learn"
                },
                "",
                72
            ),
            app.control(Assign, if replace { "Replace" } else { "Assign" }, "", 80)
        ]
        .spacing(6),
        (!app.tape.events.is_empty()).then(|| {
            text(format!("Macro  {}", short(&app.name, 45))).size(13).color(c.dim)
        }),
        hint.map(|message| text(message).size(12).color(if app.error { c.error } else { c.dim }))
    ]
    .spacing(12)
    .into()
}
