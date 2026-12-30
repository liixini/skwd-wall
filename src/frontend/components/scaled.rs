#[cfg(test)]
mod tests;

use iced::advanced::{
    Clipboard, Layout, Overlay, Shell, Widget, layout, mouse, overlay, renderer, widget,
};
use iced::widget::{Space, Stack};
use iced::{Element, Event, Length, Point, Rectangle, Size, Theme, Transformation, Vector};

struct Scaled<'a, Message> {
    content: Element<'a, Message>,
    size: Size,
    scale: f32,
    clip: Option<Rectangle>,
}

fn placed(bounds: Rectangle, scale: f32) -> Transformation {
    Transformation::translate(bounds.x, bounds.y)
        * Transformation::scale(scale)
        * Transformation::translate(-bounds.x, -bounds.y)
}

fn shown(
    bounds: Rectangle,
    scale: f32,
    clip: Option<Rectangle>,
    viewport: &Rectangle,
) -> Option<Rectangle> {
    let seen = bounds.intersection(viewport)?;
    let Some(clip) = clip else { return Some(seen) };
    ((clip + Vector::new(bounds.x, bounds.y)) * placed(bounds, scale)).intersection(&seen)
}

fn inward(bounds: Rectangle, scale: f32, at: Point) -> Point {
    Point::new(bounds.x + (at.x - bounds.x) / scale, bounds.y + (at.y - bounds.y) / scale)
}

fn seen(bounds: Rectangle, scale: f32, cursor: mouse::Cursor) -> mouse::Cursor {
    match cursor {
        mouse::Cursor::Available(at) if bounds.contains(at) => {
            mouse::Cursor::Available(inward(bounds, scale, at))
        }
        mouse::Cursor::Available(_) | mouse::Cursor::Unavailable => mouse::Cursor::Unavailable,
        mouse::Cursor::Levitating(at) => mouse::Cursor::Levitating(inward(bounds, scale, at)),
    }
}

fn reached(bounds: Rectangle, scale: f32, cursor: mouse::Cursor) -> mouse::Cursor {
    match cursor {
        mouse::Cursor::Available(at) => mouse::Cursor::Available(inward(bounds, scale, at)),
        mouse::Cursor::Levitating(at) => mouse::Cursor::Levitating(inward(bounds, scale, at)),
        mouse::Cursor::Unavailable => mouse::Cursor::Unavailable,
    }
}

fn mapped(bounds: Rectangle, scale: f32, event: &Event) -> Event {
    match event {
        Event::Mouse(mouse::Event::CursorMoved { position }) => {
            Event::Mouse(mouse::Event::CursorMoved { position: inward(bounds, scale, *position) })
        }
        other => other.clone(),
    }
}

struct Zoomed<'a, Message> {
    inner: overlay::Element<'a, Message, Theme, iced::Renderer>,
    bounds: Rectangle,
    scale: f32,
}

impl<'a, Message: 'a> Zoomed<'a, Message> {
    fn boxed(self) -> overlay::Element<'a, Message, Theme, iced::Renderer> {
        overlay::Element::new(Box::new(self))
    }
}

impl<Message> Overlay<Message, Theme, iced::Renderer> for Zoomed<'_, Message> {
    fn layout(&mut self, renderer: &iced::Renderer, bounds: Size) -> layout::Node {
        let far = inward(self.bounds, self.scale, Point::new(bounds.width, bounds.height));
        self.inner.as_overlay_mut().layout(renderer, Size::new(far.x, far.y))
    }

    fn draw(
        &self,
        renderer: &mut iced::Renderer,
        theme: &Theme,
        style: &renderer::Style,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
    ) {
        use iced::advanced::Renderer as _;
        let cursor = reached(self.bounds, self.scale, cursor);
        renderer.with_transformation(placed(self.bounds, self.scale), |renderer| {
            self.inner.as_overlay().draw(renderer, theme, style, layout, cursor);
        });
    }

    fn operate(
        &mut self,
        layout: Layout<'_>,
        renderer: &iced::Renderer,
        operation: &mut dyn widget::Operation,
    ) {
        self.inner.as_overlay_mut().operate(layout, renderer, operation);
    }

    fn update(
        &mut self,
        event: &Event,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &iced::Renderer,
        clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
    ) {
        self.inner.as_overlay_mut().update(
            &mapped(self.bounds, self.scale, event),
            layout,
            reached(self.bounds, self.scale, cursor),
            renderer,
            clipboard,
            shell,
        );
    }

    fn mouse_interaction(
        &self,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &iced::Renderer,
    ) -> mouse::Interaction {
        let cursor = reached(self.bounds, self.scale, cursor);
        self.inner.as_overlay().mouse_interaction(layout, cursor, renderer)
    }

    fn overlay<'b>(
        &'b mut self,
        layout: Layout<'b>,
        renderer: &iced::Renderer,
    ) -> Option<overlay::Element<'b, Message, Theme, iced::Renderer>> {
        let (bounds, scale) = (self.bounds, self.scale);
        let inner = self.inner.as_overlay_mut().overlay(layout, renderer)?;
        Some(Zoomed { inner, bounds, scale }.boxed())
    }

    fn index(&self) -> f32 {
        self.inner.as_overlay().index()
    }
}

impl<Message> Widget<Message, Theme, iced::Renderer> for Scaled<'_, Message> {
    fn children(&self) -> Vec<widget::Tree> {
        vec![widget::Tree::new(&self.content)]
    }

    fn diff(&self, tree: &mut widget::Tree) {
        tree.diff_children(std::slice::from_ref(&self.content));
    }

    fn size(&self) -> Size<Length> {
        Size::new(
            Length::Fixed(self.size.width * self.scale),
            Length::Fixed(self.size.height * self.scale),
        )
    }

    fn layout(
        &mut self,
        tree: &mut widget::Tree,
        renderer: &iced::Renderer,
        _limits: &layout::Limits,
    ) -> layout::Node {
        let limits = layout::Limits::new(self.size, self.size);
        let child = self.content.as_widget_mut().layout(&mut tree.children[0], renderer, &limits);
        layout::Node::with_children(self.size * self.scale, vec![child])
    }

    fn update(
        &mut self,
        tree: &mut widget::Tree,
        event: &Event,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &iced::Renderer,
        clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
        _viewport: &Rectangle,
    ) {
        let bounds = layout.bounds();
        let Some(child) = layout.children().next() else { return };
        let inner = Rectangle::new(bounds.position(), self.size);
        self.content.as_widget_mut().update(
            &mut tree.children[0],
            &mapped(bounds, self.scale, event),
            child,
            seen(bounds, self.scale, cursor),
            renderer,
            clipboard,
            shell,
            &inner,
        );
    }

    fn mouse_interaction(
        &self,
        tree: &widget::Tree,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        _viewport: &Rectangle,
        renderer: &iced::Renderer,
    ) -> mouse::Interaction {
        let bounds = layout.bounds();
        let Some(child) = layout.children().next() else { return mouse::Interaction::default() };
        let inner = Rectangle::new(bounds.position(), self.size);
        self.content.as_widget().mouse_interaction(
            &tree.children[0],
            child,
            seen(bounds, self.scale, cursor),
            &inner,
            renderer,
        )
    }

    fn operate(
        &mut self,
        tree: &mut widget::Tree,
        layout: Layout<'_>,
        renderer: &iced::Renderer,
        operation: &mut dyn widget::Operation,
    ) {
        let Some(child) = layout.children().next() else { return };
        self.content.as_widget_mut().operate(&mut tree.children[0], child, renderer, operation);
    }

    fn overlay<'b>(
        &'b mut self,
        tree: &'b mut widget::Tree,
        layout: Layout<'b>,
        renderer: &iced::Renderer,
        _viewport: &Rectangle,
        translation: Vector,
    ) -> Option<overlay::Element<'b, Message, Theme, iced::Renderer>> {
        let (bounds, scale) = (layout.bounds(), self.scale);
        let child = layout.children().next()?;
        let inner = Rectangle::new(bounds.position(), self.size);
        let inner = self.content.as_widget_mut().overlay(
            &mut tree.children[0],
            child,
            renderer,
            &inner,
            translation * scale.recip(),
        )?;
        Some(Zoomed { inner, bounds, scale }.boxed())
    }

    fn draw(
        &self,
        tree: &widget::Tree,
        renderer: &mut iced::Renderer,
        theme: &Theme,
        style: &renderer::Style,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
    ) {
        use iced::advanced::Renderer as _;
        let bounds = layout.bounds();
        let Some(clip) = shown(bounds, self.scale, self.clip, viewport) else { return };
        let Some(child) = layout.children().next() else { return };
        let inner = Rectangle::new(bounds.position(), self.size);
        renderer.with_layer(clip, |renderer| {
            renderer.with_transformation(placed(bounds, self.scale), |renderer| {
                self.content.as_widget().draw(
                    &tree.children[0],
                    renderer,
                    theme,
                    style,
                    child,
                    seen(bounds, self.scale, cursor),
                    &inner,
                );
            });
        });
    }
}

pub fn scaled<'a, Message: 'a>(
    content: impl Into<Element<'a, Message>>,
    size: Size,
    scale: f32,
) -> Element<'a, Message> {
    Element::new(Scaled { content: content.into(), size, scale, clip: None })
}

pub fn clipped<'a, Message: 'a>(
    content: impl Into<Element<'a, Message>>,
    size: Size,
    clip: Rectangle,
) -> Element<'a, Message> {
    Element::new(Scaled { content: content.into(), size, scale: 1.0, clip: Some(clip) })
}

pub fn layered<'a, Message: 'a>(content: impl Into<Element<'a, Message>>) -> Element<'a, Message> {
    Stack::new().push(content).push_under(Space::new()).clip(true).into()
}
