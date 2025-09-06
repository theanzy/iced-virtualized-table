use iced::{
    Element,
    widget::{Scrollable, Space, column, container, keyed_column, scrollable},
};

pub struct List<'a, Item, Message, View> {
    items: &'a [Item],
    offset_y: f32,
    window_height: f32,
    item_height: f32,
    on_scroll: Option<fn(scrollable::AbsoluteOffset) -> Message>,
    item_view: View,
    scroll_id: Option<scrollable::Id>,
    scrollbar: scrollable::Scrollbar,
}

impl<'a, Item, Message, View> List<'a, Item, Message, View> {
    pub fn new(view: View) -> Self {
        Self {
            items: &[],
            offset_y: 0.0,
            window_height: 300.0,
            item_height: 40.0,
            on_scroll: None,
            item_view: view,
            scroll_id: None,
            scrollbar: scrollable::Scrollbar::default(),
        }
    }

    pub fn offset_y(mut self, val: f32) -> Self {
        self.offset_y = val;
        self
    }

    pub fn items(mut self, items: &'a [Item]) -> Self {
        self.items = items;
        self
    }

    pub fn window_height(mut self, val: f32) -> Self {
        self.window_height = val;
        self
    }

    pub fn item_height(mut self, val: f32) -> Self {
        self.item_height = val;
        self
    }

    pub fn on_scroll(mut self, on_scroll: fn(scrollable::AbsoluteOffset) -> Message) -> Self {
        self.on_scroll = Some(on_scroll);
        self
    }

    pub fn on_scroll_optional(
        mut self,
        on_scroll: Option<fn(scrollable::AbsoluteOffset) -> Message>,
    ) -> Self {
        self.on_scroll = on_scroll;
        self
    }
}

impl<'a, Item, Message, View> From<List<'a, Item, Message, View>> for Element<'a, Message>
where
    Message: 'a + Clone,
    View: for<'b> ViewItem<'b, Item, Message>,
{
    fn from(value: List<'a, Item, Message, View>) -> Self {
        list_view(
            value.items,
            value.item_view,
            value.window_height,
            value.item_height,
            value.offset_y,
            value.on_scroll,
            value.scroll_id,
            value.scrollbar,
        )
        .into()
    }
}

pub fn list<Item, Message, ItemView>(view: ItemView) -> List<'static, Item, Message, ItemView> {
    List::new(view)
}

pub fn list_view<'a, Item, Message>(
    items: &'a [Item],
    item_view: impl for<'b> ViewItem<'a, Item, Message>,
    window_height: f32,
    item_height: f32,
    offset_y: f32,
    scroll_message: Option<impl Fn(scrollable::AbsoluteOffset) -> Message + 'a>,
    scroll_id: Option<scrollable::Id>,
    scrollbar: scrollable::Scrollbar,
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
            .map(|(i, val)| {
                (
                    i,
                    container(item_view.view(i, val)).height(item_height).into(),
                )
            }),
    )
    .into();

    let mut s = scrollable(
        column![Space::with_height(start_index * item_height), items_view]
            .height(items.len() as f32 * item_height),
    )
    .height(window_height)
    .direction(scrollable::Direction::Both {
        vertical: scrollbar,
        horizontal: scrollbar,
    });

    if let Some(msg) = scroll_message {
        s = s.on_scroll(move |v| msg(v.absolute_offset()))
    }
    if let Some(id) = scroll_id {
        s = s.id(id)
    }

    s
}

pub trait ViewItem<'a, Item, Message> {
    fn view(&self, index: usize, item: &'a Item) -> impl Into<Element<'a, Message>>;
}

impl<'a, T, State, Message> ViewItem<'a, State, Message> for T
where
    T: Fn(usize, &'a State) -> Element<'a, Message>,
    State: 'static,
{
    fn view(&self, index: usize, state: &'a State) -> impl Into<Element<'a, Message>> {
        self(index, state)
    }
}
