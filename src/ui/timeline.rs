// Made by Nordan
use super::{Message, Palette, Tape};
use iced::{
    Border, Fill, Length, Rectangle, Renderer, Size, Theme,
    advanced::{
        Layout, Renderer as _, Widget, layout, mouse, renderer,
        widget::{Tree, tree},
    },
};
use std::sync::{Arc, Weak};

const BARS: usize = 76;
const HEIGHT: f32 = 16.0;
const GAP: f32 = 3.0;

pub(super) struct Timeline<'a> {
    pub tape: Option<&'a Arc<Tape>>,
    pub has_events: bool,
    pub fraction: f32,
    pub colors: Palette,
}

struct Histogram {
    tape: Weak<Tape>,
    heights: [u8; BARS],
}

impl Histogram {
    fn new(tape: &Arc<Tape>) -> Self {
        let mut previous = 0;
        let heights = std::array::from_fn(|i| {
            let end = (i + 1) as u64 * (u64::from(tape.duration_ms) + 1);
            let next = tape
                .events
                .partition_point(|(ms, _)| u64::from(*ms) * (BARS as u64) < end);
            let amount = next - previous;
            previous = next;
            if amount == 0 {
                4
            } else {
                8 + (amount.ilog2() * 2).min(8) as u8
            }
        });
        Self {
            tape: Arc::downgrade(tape),
            heights,
        }
    }
}

impl Widget<Message, Theme, Renderer> for Timeline<'_> {
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<Option<Histogram>>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(self.tape.map(Histogram::new))
    }

    fn diff(&self, tree: &mut Tree) {
        // A weak reference keeps the allocation identity unique without retaining the events.
        let cached = tree.state.downcast_mut::<Option<Histogram>>();
        if cached.as_ref().map(|h| h.tape.as_ptr()) != self.tape.map(Arc::as_ptr) {
            *cached = self.tape.map(Histogram::new);
        }
    }

    fn size(&self) -> Size<Length> {
        Size::new(Fill, Length::Fixed(HEIGHT))
    }

    fn layout(&mut self, _: &mut Tree, _: &Renderer, limits: &layout::Limits) -> layout::Node {
        layout::atomic(limits, Fill, HEIGHT)
    }

    fn draw(
        &self,
        tree: &Tree,
        renderer: &mut Renderer,
        _: &Theme,
        _: &renderer::Style,
        layout: Layout<'_>,
        _: mouse::Cursor,
        viewport: &Rectangle,
    ) {
        let bounds = layout.bounds();
        let width = (bounds.width - GAP * (BARS - 1) as f32) / BARS as f32;
        if width <= 0.0 || !bounds.intersects(viewport) {
            return;
        }
        let histogram = tree.state.downcast_ref::<Option<Histogram>>();
        let mut x = 0.0;
        for i in 0..BARS {
            let height = match histogram {
                Some(h) => h.heights[i],
                None if i.is_multiple_of(5) => 10,
                None => 5,
            };
            let color = if (i as f32) < self.fraction * BARS as f32 {
                self.colors.focus
            } else if height > 5 && self.has_events {
                self.colors.event
            } else {
                self.colors.tick
            };
            let height = f32::from(height);
            renderer.fill_quad(
                renderer::Quad {
                    bounds: Rectangle {
                        x: bounds.x + x,
                        y: bounds.y + (bounds.height - height) / 2.0,
                        width,
                        height,
                    },
                    border: Border::default().rounded(2),
                    ..Default::default()
                },
                color,
            );
            // Match the order of the width and spacing additions in Iced's row layout.
            x += width;
            x += GAP;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{tape::Action, ui::GRAPHITE};

    fn timeline(tape: Option<&Arc<Tape>>) -> iced::Element<'_, Message> {
        iced::Element::new(Timeline {
            tape,
            has_events: true,
            fraction: 0.0,
            colors: GRAPHITE,
        })
    }

    #[test]
    fn histogram_tracks_replacements_with_the_same_length_and_duration() {
        let mut tape = Tape::new();
        tape.duration_ms = BARS as u32 - 1;
        tape.events = vec![(0, Action::Move(3, 5)); 16];
        let mut tape = Arc::new(tape);
        let mut tree = Tree::new(timeline(Some(&tape)).as_widget());
        let heights = |tree: &Tree| {
            tree.state
                .downcast_ref::<Option<Histogram>>()
                .as_ref()
                .map(|h| h.heights)
        };
        assert_eq!(heights(&tree).unwrap()[0], 16);
        let last = tape.duration_ms;
        Arc::make_mut(&mut tape).events[15].0 = last;
        tree.diff(timeline(Some(&tape)).as_widget());
        let bars = heights(&tree).unwrap();
        assert_eq!((bars[0], bars[1], bars[BARS - 1]), (14, 4, 8));
        tree.diff(timeline(None).as_widget());
        assert!(heights(&tree).is_none());
    }
}
