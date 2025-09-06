use iced::{
    Element, Length,
    widget::{Scrollable, Space, column, keyed_column, scrollable},
};

pub fn list_view<'a, Item, Message>(
    items: &'a [Item],
    item_view: impl for<'b> Fn(&'b Item) -> Element<'b, Message>,
    window_height: f32,
    item_height: f32,
    offset_y: f32,
    scroll_message: impl Fn(scrollable::Viewport) -> Message + 'a,
) -> Scrollable<'a, Message>
where
    Message: Clone + 'a,
{
    let overscan = 10.0;
    let start_index = (offset_y / item_height as f32).floor().max(0.0).floor();
    let visible_count = (window_height / item_height).floor();
    let render_count = (visible_count + 2.0 * overscan)
        .min(items.len() as f32 - start_index)
        .floor();
    let items_view: Element<_> = keyed_column(
        items[start_index as usize..(start_index + render_count) as usize]
            .iter()
            .enumerate()
            .map(|(i, val)| (i, item_view(val))),
    )
    .width(Length::Fill)
    .into();

    scrollable(
        column![Space::with_height(start_index * item_height), items_view]
            .height(items.len() as f32 * item_height),
    )
    .on_scroll(scroll_message)
    .height(window_height)
}

pub trait ItemView<'a, Item, Message, Theme, Renderer> {
    type Row;
    fn view(&self, a: &'a Item) -> impl Into<Element<'a, Message, Theme, Renderer>>;
}
