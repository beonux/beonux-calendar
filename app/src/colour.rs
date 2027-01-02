// SPDX-License-Identifier: GPL-3.0-or-later
//! The eight colours of events, and a compact colour dot that opens the picker and shared label.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use beonux_calendar_core::Colour;
use beonux_look::field;
use gtk::accessible::Property;
use gtk::prelude::*;
use gtk::{gdk, gio};

use crate::words::say;

/// One colour as it is seen: a strip, and the soft ground behind the words. First in the light look, then in the dark.
type Seen = [(&'static str, &'static str); 2];

/// The name of each colour and its values, in the order of [`Colour::ALL`].
const SEEN: [(&str, Seen); 8] = [
    ("Indigo", [("#4641C7", "#E4E8FF"), ("#8E9AFF", "#22264A")]),
    ("Blue", [("#047AD1", "#DBECFE"), ("#7CBDFF", "#0C2C49")]),
    ("Teal", [("#027C7C", "#BFF6F5"), ("#40E5E5", "#003132")]),
    ("Green", [("#018D32", "#D2F4D5"), ("#4EDF6B", "#103216")]),
    ("Yellow", [("#9F7B00", "#F9E8C0"), ("#FFDA7E", "#362800")]),
    ("Orange", [("#C35B00", "#FEE3D5"), ("#FF9555", "#431F08")]),
    ("Red", [("#C90D23", "#FEE2DF"), ("#F75D59", "#451B19")]),
    ("Pink", [("#D22488", "#FEE0EC"), ("#FF8CC1", "#421B2D")]),
];

/// The line around an event in the dark look, where the grounds alone are close to the page. Same order.
const RIMS: [&str; 8] = [
    "#5D66AE", "#406F9D", "#197778", "#2A7B3A", "#806A2F", "#9F592E", "#B74542", "#9F5276",
];

/// What a style sheet calls the values of each colour.
fn sheet(dark: bool) -> String {
    let rule = |((colour, (_, seen)), rim): ((Colour, &(&str, Seen)), &str)| {
        let (strip, ground) = seen[usize::from(dark)];
        let rim = if dark { rim } else { "transparent" };
        format!(
            ".{} {{ --strip: {strip}; --ground: {ground}; --rim: {rim}; }}\n",
            colour.name()
        )
    };
    Colour::ALL.into_iter().zip(&SEEN).zip(RIMS).map(rule).collect()
}

/// Make the colours known to every window, and follow the desktop between light and dark as `beonux_look` does.
pub fn install() {
    const ID: &str = "org.gnome.desktop.interface";
    const KEY: &str = "color-scheme";
    let provider = gtk::CssProvider::new();
    let display = gdk::Display::default().expect("GTK has started, so it has a screen");
    let level = gtk::STYLE_PROVIDER_PRIORITY_APPLICATION;
    gtk::style_context_add_provider_for_display(&display, &provider, level);
    let schema = gio::SettingsSchemaSource::default().and_then(|source| source.lookup(ID, true));
    let settings = schema
        .filter(|schema| schema.has_key(KEY))
        .map(|_| gio::Settings::new(ID));
    let load = move |settings: Option<&gio::Settings>| {
        // A desktop that does not say what it wants gets the dark look.
        let is_dark = settings.is_none_or(|settings| settings.string(KEY) == "prefer-dark");
        provider.load_from_string(&sheet(is_dark));
    };
    load(settings.as_ref());
    if let Some(settings) = settings {
        settings.connect_changed(Some(KEY), move |settings, _| load(Some(settings)));
        // The signal lasts as long as the object, so keep it for the whole run.
        std::mem::forget(settings);
    }
}

/// Give a part of the window the colour of its event.
pub fn paint(widget: &impl IsA<gtk::Widget>, colour: Colour) {
    widget.add_css_class(colour.name());
}

/// A compact inline colour dot whose popover holds the eight colours and the shared label.
pub struct ColourFields {
    /// The compact dot button beside the title field.
    pub button: gtk::MenuButton,
    dot: gtk::Box,
    colours: Vec<gtk::ToggleButton>,
    label: gtk::Entry,
    /// The label of each colour, as the calendar has it or as it was typed since.
    labels: RefCell<[String; 8]>,
    chosen: Cell<usize>,
}

impl ColourFields {
    /// A dot button with the first colour chosen.
    pub fn new() -> Rc<Self> {
        let label = field::field(&say("Label"), &say("Label"));
        label.set_hexpand(true);
        let colours: Vec<_> = SEEN.iter().zip(Colour::ALL).map(swatch).collect();
        let dot = gtk::Box::builder()
            .css_classes(["dot"])
            .halign(gtk::Align::Center)
            .valign(gtk::Align::Center)
            .build();
        let content = build_popover_body(&colours, &label);
        let popover = gtk::Popover::builder()
            .child(&content)
            .has_arrow(false)
            .css_classes(["lines", "colour-popover"])
            .build();
        let button = gtk::MenuButton::builder()
            .child(&dot)
            .popover(&popover)
            .css_classes(["colour-dot"])
            .valign(gtk::Align::Center)
            .build();
        button.set_tooltip_text(Some(&say("Change colour")));
        button.update_property(&[Property::Label(&say("Change colour"))]);
        let this = Rc::new(Self {
            button,
            dot,
            colours,
            label,
            labels: RefCell::default(),
            chosen: Cell::new(0),
        });
        this.paint_dot(Colour::default());
        this.bind_signals();
        this
    }

    fn bind_signals(self: &Rc<Self>) {
        for (at, button) in self.colours.iter().enumerate() {
            let weak = Rc::downgrade(self);
            button.connect_toggled(move |button| {
                let chosen = weak.upgrade().filter(|_| button.is_active());
                chosen.iter().for_each(|this| this.turn(at));
            });
        }
        let weak = Rc::downgrade(self);
        self.label.connect_activate(move |label| {
            if let Some(this) = weak.upgrade() {
                this.button.popdown();
            }
            let _ = label.activate_action("win.enter", None);
        });
    }

    fn paint_dot(&self, colour: Colour) {
        for one in Colour::ALL {
            self.dot.remove_css_class(one.name());
            self.button.remove_css_class(one.name());
        }
        paint(&self.dot, colour);
        paint(&self.button, colour);
        let name = say(SEEN[colour as usize].0);
        self.button
            .set_tooltip_text(Some(&format!("{} ({})", say("Change colour"), name)));
    }

    /// Another colour has another label. What was typed for the one before is not lost.
    fn turn(&self, at: usize) {
        let before = self.chosen.replace(at);
        let typed = self.label.text().to_string();
        let mut labels = self.labels.borrow_mut();
        labels[before] = typed;
        self.label.set_text(&labels[at]);
        self.paint_dot(Colour::ALL[at]);
    }

    /// Show this colour, and what the person calls each of them.
    pub fn set(&self, labels: &[String; 8], colour: Colour) {
        let at = colour as usize;
        self.chosen.set(at);
        self.labels.replace(labels.clone());
        self.label.set_text(&labels[at]);
        self.colours[at].set_active(true);
        self.paint_dot(colour);
    }

    /// The colour that is chosen, and its label.
    pub fn get(&self) -> (Colour, String) {
        (Colour::ALL[self.chosen.get()], self.label.text().into())
    }
}

fn build_popover_body(colours: &[gtk::ToggleButton], label: &gtk::Entry) -> gtk::Box {
    let quiet = |text: String| {
        let label = gtk::Label::builder().label(text).xalign(0.0).wrap(true);
        label.css_classes(["quiet"]).build()
    };
    let grid = gtk::Grid::builder()
        .column_homogeneous(true)
        .row_homogeneous(true)
        .column_spacing(2)
        .row_spacing(2)
        .css_classes(["colours"])
        .build();
    grid.update_property(&[Property::Label(&say("Colour"))]);
    for (at, button) in colours.iter().enumerate() {
        button.set_group(colours.first().filter(|first| *first != button));
        grid.attach(button, (at % 4) as i32, (at / 4) as i32, 1, 1);
    }
    let body = gtk::Box::builder()
        .orientation(gtk::Orientation::Vertical)
        .spacing(5)
        .build();
    body.append(&quiet(say("Colour")));
    body.append(&grid);
    body.append(&quiet(say("Label")));
    body.append(label);
    body.append(&quiet(say("Every event with this colour has this label.")));
    body
}

/// A colour with its name below it. The chosen one has a tick, so nobody has to tell colours apart.
fn swatch(((name, _), colour): (&(&str, Seen), Colour)) -> gtk::ToggleButton {
    let dot = gtk::Image::builder()
        .icon_name(beonux_look::symbol::known("emblem-ok-symbolic"))
        .pixel_size(13)
        .halign(gtk::Align::Center)
        .css_classes(["dot"])
        .build();
    let name = say(name);
    let both = gtk::Box::new(gtk::Orientation::Vertical, 3);
    both.append(&dot);
    both.append(&gtk::Label::new(Some(&name)));
    let button = gtk::ToggleButton::builder()
        .child(&both)
        .css_classes(["colour"])
        .build();
    button.update_property(&[Property::Label(&name)]);
    paint(&button, colour);
    button
}

#[cfg(test)]
mod tests {
    use beonux_look::colours::{DUSK, PORCELAIN};

    use super::*;

    /// The relative luminance of WCAG 2.
    fn luminance(colour: &str) -> f64 {
        let part = |at: usize| {
            let part = f64::from(u8::from_str_radix(&colour[at..at + 2], 16).unwrap()) / 255.0;
            if part <= 0.04045 {
                part / 12.92
            } else {
                ((part + 0.055) / 1.055).powf(2.4)
            }
        };
        0.2126 * part(1) + 0.7152 * part(3) + 0.0722 * part(5)
    }

    fn contrast(one: &str, other: &str) -> f64 {
        let (one, other) = (luminance(one), luminance(other));
        (one.max(other) + 0.05) / (one.min(other) + 0.05)
    }

    #[test]
    fn words_reach_aaa_on_each_colour_and_each_strip_can_be_seen() {
        for (name, seen) in SEEN {
            for (look, (strip, ground)) in [PORCELAIN, DUSK].into_iter().zip(seen) {
                for words in [look.text, look.quiet] {
                    assert!(contrast(words, ground) >= 7.0, "{words} on {name} {ground}");
                }
                for behind in [ground, look.page, look.card, look.raised] {
                    assert!(contrast(strip, behind) >= 3.0, "{name} {strip} on {behind}");
                }
                assert!(contrast(look.ink, strip) >= 3.0, "the tick on {name} {strip}");
            }
        }
    }

    #[test]
    fn an_event_stands_out_from_a_dark_page() {
        for (rim, (name, _)) in RIMS.into_iter().zip(SEEN) {
            for behind in [DUSK.page, DUSK.card, DUSK.raised] {
                assert!(contrast(rim, behind) >= 3.0, "{name} {rim} on {behind}");
            }
        }
    }

    #[test]
    fn the_names_follow_the_order_of_the_colours() {
        for (colour, (name, _)) in Colour::ALL.into_iter().zip(SEEN) {
            assert_eq!(name.to_lowercase(), colour.name());
            assert!(say(name).len() > 2);
        }
        for dark in [false, true] {
            assert_eq!(sheet(dark).lines().count(), 8);
        }
        assert!(sheet(true).contains(".blue { --strip: #7CBDFF; --ground: #0C2C49; --rim: #406F9D; }"));
    }
}
