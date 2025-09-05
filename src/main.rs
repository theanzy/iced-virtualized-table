use iced::{
    self, Color, Element, Length,
    widget::{Scrollable, Space, column, container, keyed_column, scrollable, text},
};
fn main() -> iced::Result {
    iced::application("Virt list", Application::update, Application::view).run()
}

#[derive(Debug, Clone, Copy)]
enum Message {
    Scroll(scrollable::Viewport),
}

struct Application {
    items: Vec<String>,
    offset_y: f32,
}

impl Application {
    fn update(&mut self, message: Message) {
        match message {
            Message::Scroll(viewport) => self.offset_y = viewport.absolute_offset().y,
        }
    }

    fn view(&self) -> Element<'_, Message> {
        column![
            text(format!("offset y = {}", self.offset_y)),
            container(text("empty spacing")).style(container::rounded_box),
            Self::list_view(300.0, &self.items, 50.0, self.offset_y)
        ]
        .into()
    }

    fn list_view(
        window_height: f32,
        items: &Vec<String>,
        item_height: f32,
        offset_y: f32,
    ) -> Scrollable<'_, Message> {
        let overscan = 10;
        let start_index = (offset_y / item_height as f32).floor().max(0.0).floor();
        let render_count = ((window_height as f32 / item_height as f32).floor()
            + 2.0 * overscan as f32)
            .min(items.len() as f32 - start_index as f32)
            .floor();

        let items_view: Element<_> = keyed_column(
            items[start_index as usize..(start_index + render_count) as usize]
                .iter()
                .enumerate()
                .map(|(i, val)| {
                    (
                        i,
                        text(val)
                            .height(item_height)
                            .color(if i % 2 == 0 {
                                Color::WHITE
                            } else {
                                Color::from_rgb(0.1, 0.8, 0.5)
                            })
                            .into(),
                    )
                }),
        )
        .width(Length::Fill)
        .into();

        scrollable(
            column![Space::with_height(start_index * item_height), items_view]
                .height(items.len() as f32 * item_height),
        )
        .on_scroll(Message::Scroll)
        .height(window_height)
    }
}

impl Default for Application {
    fn default() -> Self {
        Self {
            offset_y: 0.0,
            items: (0..100000).map(|i| format!("item content {i}")).collect(),
        }
    }
}
