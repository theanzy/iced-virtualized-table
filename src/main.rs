mod list;

use iced::{
    self, Color, Element, Length,
    widget::{Column, Scrollable, Space, column, container, keyed_column, scrollable, text},
};

use crate::list::ItemView;

fn main() -> iced::Result {
    iced::application("Virt list", Application::update, Application::view).run()
}

#[derive(Debug, Clone, Copy)]
enum Message {
    Scroll(scrollable::Viewport),
}

struct Application {
    items: Vec<MyItem>,
    offset_y: f32,
}

impl Application {
    fn update(&mut self, message: Message) {
        match message {
            Message::Scroll(viewport) => self.offset_y = viewport.absolute_offset().y,
        }
    }

    fn view(&self) -> Column<'_, Message> {
        let v = list::list_view(
            &self.items,
            item_view,
            500.0,
            50.0,
            self.offset_y,
            Message::Scroll,
        );
        column![
            text(format!("offset y = {}", self.offset_y)),
            container(text("empty spacing")).style(container::rounded_box),
            v
        ]
    }
}

impl Default for Application {
    fn default() -> Self {
        Self {
            offset_y: 0.0,
            items: (0..100000)
                .map(|i| MyItem {
                    id: i as usize,
                    title: format!("title {}", i),
                })
                .collect(),
        }
    }
}

struct MyItem {
    pub id: usize,
    pub title: String,
}

fn item_view(item: &MyItem) -> Element<'_, Message> {
    text(&item.title).into()
}
