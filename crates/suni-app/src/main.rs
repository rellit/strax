//! Placeholder window; replaced by the editor in Z3.

fn view(_: &()) -> iced::Element<'_, ()> {
    iced::widget::text("Suni").into()
}

fn main() -> iced::Result {
    iced::run(|_: &mut (), _: ()| {}, view)
}
