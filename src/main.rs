mod list;
mod table;

use crate::table::table;
use iced::{
    self, Border, Color, Element, Length, Task,
    border::Radius,
    widget::{
        Column, TextInput, checkbox, column, container, horizontal_rule, rule, scrollable, text,
        text_input,
    },
};

fn main() -> iced::Result {
    iced::application("Virt list", Application::update, Application::view).run()
}

#[derive(Debug, Clone, Copy)]
enum Message {
    Scroll(scrollable::AbsoluteOffset),
}

struct Application {
    items: Vec<Todo>,
    offset: scrollable::AbsoluteOffset,
    col_header_id: scrollable::Id,
    body_id: scrollable::Id,
    columns: Vec<TodoCol>,
}

impl Application {
    fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::Scroll(offset) => {
                self.offset = offset;
                scrollable::scroll_to(self.col_header_id.clone(), offset)
            }
        }
    }

    fn view(&self) -> Column<'_, Message> {
        let table = table(
            self.col_header_id.clone(),
            self.body_id.clone(),
            &self.columns,
            &self.items,
            Message::Scroll,
            self.offset,
        );
        column![
            text(format!(
                "offset x = {}, y = {}",
                self.offset.x, self.offset.y
            )),
            container(text("empty spacing")).style(container::rounded_box),
            table,
        ]
    }
}

impl Default for Application {
    fn default() -> Self {
        Self {
            offset: scrollable::AbsoluteOffset::default(),
            items: (0..100000)
                .map(|i| Todo {
                    id: i as usize,
                    title: format!("title {}", i),
                    done: false,
                })
                .collect(),
            body_id: scrollable::Id::unique(),
            col_header_id: scrollable::Id::unique(),
            columns: vec![
                TodoCol::new("id", 100.0),
                TodoCol::new("title", 300.0),
                TodoCol::new("done", 100.0),
            ],
        }
    }
}

struct Todo {
    pub id: usize,
    pub title: String,
    pub done: bool,
}

struct TodoCol {
    name: String,
    width: f32,
}

impl TodoCol {
    pub fn new<T: AsRef<str>>(name: T, width: f32) -> Self {
        Self {
            name: name.as_ref().to_string(),
            width,
        }
    }
}

fn text_nonedit<'a, T: AsRef<str>>(val: T) -> TextInput<'a, Message> {
    text_input("", val.as_ref()).style(|s, _s| text_input::Style {
        border: Border::default().color(Color::from_rgba(0.0, 0.0, 0.0, 0.0)),
        ..text_input::default(s, text_input::Status::Active)
    })
}

impl<'a> table::TableColumn<'a, Todo, Message> for TodoCol {
    fn header(&self) -> impl Into<Element<'a, Message>> {
        container(column![
            container(text(self.name.to_string()))
                .padding([0, 10])
                .center_y(Length::Fill),
            horizontal_rule(3.0)
        ])
        .height(Length::Fill)
        .width(Length::Fill)
    }

    fn cell(&self, row: &'a Todo, _idx: usize) -> impl Into<Element<'a, Message>> {
        let val: Element<'a, Message> = match self.name.as_str() {
            "id" => text_nonedit(&row.id.to_string()).into(),
            "title" => text_nonedit(&row.title).into(),
            "done" => checkbox("ok", row.done).into(),
            _ => text("undefined").into(),
        };
        container(column![
            container(val).padding([0, 10]).center_y(Length::Fill),
            horizontal_rule(1).style(|_theme| rule::Style {
                color: Color::from_rgba(1.0, 1.0, 1.0, 0.05),
                width: 1,
                radius: Radius::default(),
                fill_mode: rule::FillMode::Full,
            }),
        ])
        .height(Length::Fill)
        .width(Length::Fill)
    }

    fn width(&self) -> f32 {
        self.width
    }
}
