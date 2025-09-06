mod list;

use iced::{
    self, Element, Length,
    widget::{Column, column, container, scrollable, text},
};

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
        let content = list::list(item_view)
            .items(&self.items)
            .window_height(500.0)
            .item_height(30.0)
            .offset_y(self.offset_y)
            .on_scroll(Message::Scroll);
        column![
            text(format!("offset y = {}", self.offset_y)),
            container(text("empty spacing")).style(container::rounded_box),
            content,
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

fn item_view(index: usize, item: &MyItem) -> Element<'_, Message> {
    let style = if index % 2 == 0 {
        container::bordered_box
    } else {
        container::dark
    };
    container(text(&item.title))
        // .padding(10)
        .style(style)
        .width(Length::Fill)
        .center_y(Length::Fill)
        .into()
}
