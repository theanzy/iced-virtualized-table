use iced::{
    Element,
    widget::{Row, column, container, scrollable},
};

use crate::list::{self};

pub struct Table<'a, Column, Row, Message> {
    header_id: scrollable::Id,
    body_id: scrollable::Id,
    cols: &'a [Column],
    rows: &'a [Row],
    sync_header: fn(scrollable::AbsoluteOffset) -> Message,
    item_height: f32,
    window_height: f32,
    scroll_offset: scrollable::AbsoluteOffset,
    scrollbar: scrollable::Scrollbar,
}

pub fn table<'a, Column, Row, Message>(
    header_id: scrollable::Id,
    body_id: scrollable::Id,
    cols: &'a [Column],
    rows: &'a [Row],
    sync_header: fn(scrollable::AbsoluteOffset) -> Message,
    scroll_offset: scrollable::AbsoluteOffset,
) -> Table<'a, Column, Row, Message> {
    Table {
        header_id,
        body_id,
        cols,
        rows,
        sync_header,
        item_height: 40.0,
        window_height: 500.00,
        scroll_offset,
        scrollbar: scrollable::Scrollbar::default().scroller_width(5).width(8),
    }
}

impl<'a, TCol, TRow, Message> From<Table<'a, TCol, TRow, Message>> for Element<'a, Message>
where
    Message: 'a + Clone,
    TCol: for<'b> TableColumn<'b, TRow, Message>,
{
    fn from(value: Table<'a, TCol, TRow, Message>) -> Self {
        let row_height = value.item_height;

        struct ItemViewInstance<'a, TCol> {
            cols: &'a [TCol],
            item_height: f32,
        }

        impl<'a, TCol, TRow, Message> list::ViewItem<'a, TRow, Message> for ItemViewInstance<'a, TCol>
        where
            TCol: TableColumn<'a, TRow, Message>,
            Message: 'a,
        {
            fn view(&self, index: usize, row: &'a TRow) -> impl Into<Element<'a, Message>> {
                row_view(&self.cols, row, index, self.item_height)
            }
        }

        let headers = scrollable(Row::with_children(value.cols.iter().map(|c| {
            container(c.header())
                .width(c.width())
                .height(row_height)
                .into()
        })))
        .direction(scrollable::Direction::Horizontal(
            scrollable::Scrollbar::new()
                .width(0)
                .margin(0)
                .scroller_width(0),
        ))
        .id(value.header_id);

        let item_view = ItemViewInstance {
            cols: value.cols,
            item_height: value.item_height,
        };

        let rows = list::list_view(
            value.rows,
            item_view,
            value.window_height,
            value.item_height,
            value.scroll_offset.y,
            Some(value.sync_header),
            Some(value.body_id),
            value.scrollbar,
        );
        column![headers, rows].into()
    }
}

fn row_view<'a, Col, R, Message>(
    cols: &'a [Col],
    val: &'a R,
    idx: usize,
    row_height: f32,
) -> Row<'a, Message>
where
    Col: TableColumn<'a, R, Message>,
    Message: 'a,
{
    Row::with_children(cols.iter().map(|c| {
        container(c.cell(val, idx))
            .height(row_height)
            .width(c.width())
            .into()
    }))
}

pub trait TableColumn<'a, R, Message> {
    fn header(&self) -> impl Into<Element<'a, Message>>;
    fn cell(&self, row: &'a R, idx: usize) -> impl Into<Element<'a, Message>>;
    fn width(&self) -> f32;
}
