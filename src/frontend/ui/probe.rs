use std::any::Any;

use iced::advanced::widget::operation::{Operation, Outcome, Scrollable};
use iced::advanced::widget::{Id, Tree};
use iced::advanced::{Clipboard, Layout, Shell, Widget, layout, mouse, overlay, renderer};
use iced::{Element, Event, Length, Rectangle, Size, Vector};
use serde::Serialize;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Gesture {
    #[default]
    Press,
    Type,
    Drag,
    Choose,
    Secondary,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ControlTag {
    pub surface: Option<&'static str>,
    pub function: String,
    pub instance: String,
    pub reason: Option<&'static str>,
    pub gesture: Gesture,
}

pub trait Pressable {
    fn control(&self) -> Option<ControlTag>;
}

#[cfg(test)]
impl Pressable for () {
    fn control(&self) -> Option<ControlTag> {
        None
    }
}

impl ControlTag {
    pub fn new(surface: &'static str, function: impl Into<String>) -> Self {
        Self { surface: Some(surface), ..Self::named(function) }
    }

    pub fn named(function: impl Into<String>) -> Self {
        let function = function.into();
        Self {
            surface: None,
            instance: function.clone(),
            function,
            reason: None,
            gesture: Gesture::Press,
        }
    }

    #[must_use]
    pub fn by(mut self, gesture: Gesture) -> Self {
        self.gesture = gesture;
        self
    }

    #[must_use]
    pub fn instance(mut self, instance: impl std::fmt::Display) -> Self {
        self.instance = format!("{}.{instance}", self.function);
        self
    }

    #[must_use]
    pub fn blocked(mut self, reason: Option<&'static str>) -> Self {
        self.reason = reason;
        self
    }

    pub fn announce(&mut self, operation: &mut dyn Operation, bounds: Rectangle) {
        operation.custom(None, bounds, self);
    }
}

struct Tagged<'a, Message, Theme, Renderer> {
    content: Element<'a, Message, Theme, Renderer>,
    marks: Vec<(ControlTag, Option<Rectangle>)>,
    scope: Option<&'static str>,
    covers: bool,
}

struct Scope(&'static str);

struct Cover;

impl<Message, Theme, Renderer: iced::advanced::Renderer> Widget<Message, Theme, Renderer>
    for Tagged<'_, Message, Theme, Renderer>
{
    fn size(&self) -> Size<Length> {
        self.content.as_widget().size()
    }

    fn size_hint(&self) -> Size<Length> {
        self.content.as_widget().size_hint()
    }

    fn children(&self) -> Vec<Tree> {
        vec![Tree::new(&self.content)]
    }

    fn diff(&self, tree: &mut Tree) {
        tree.diff_children(std::slice::from_ref(&self.content));
    }

    fn layout(
        &mut self,
        tree: &mut Tree,
        renderer: &Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        let node = self.content.as_widget_mut().layout(&mut tree.children[0], renderer, limits);
        layout::Node::with_children(node.size(), vec![node])
    }

    fn draw(
        &self,
        tree: &Tree,
        renderer: &mut Renderer,
        theme: &Theme,
        style: &renderer::Style,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
    ) {
        let inner = layout.children().next().unwrap();
        self.content.as_widget().draw(
            &tree.children[0],
            renderer,
            theme,
            style,
            inner,
            cursor,
            viewport,
        );
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &Renderer,
        operation: &mut dyn Operation,
    ) {
        let bounds = layout.bounds();
        for (tag, part) in &mut self.marks {
            let at = part.map_or(bounds, |part| part + Vector::new(bounds.x, bounds.y));
            tag.announce(operation, at);
        }
        if let Some(surface) = self.scope {
            operation.custom(None, bounds, &mut Scope(surface));
        }
        if self.covers {
            operation.custom(None, bounds, &mut Cover);
        }
        let inner = layout.children().next().unwrap();
        operation.traverse(&mut |operation| {
            self.content.as_widget_mut().operate(&mut tree.children[0], inner, renderer, operation);
        });
    }

    fn update(
        &mut self,
        tree: &mut Tree,
        event: &Event,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &Renderer,
        clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
        viewport: &Rectangle,
    ) {
        let inner = layout.children().next().unwrap();
        self.content.as_widget_mut().update(
            &mut tree.children[0],
            event,
            inner,
            cursor,
            renderer,
            clipboard,
            shell,
            viewport,
        );
    }

    fn mouse_interaction(
        &self,
        tree: &Tree,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
        renderer: &Renderer,
    ) -> mouse::Interaction {
        let inner = layout.children().next().unwrap();
        self.content.as_widget().mouse_interaction(
            &tree.children[0],
            inner,
            cursor,
            viewport,
            renderer,
        )
    }

    fn overlay<'b>(
        &'b mut self,
        tree: &'b mut Tree,
        layout: Layout<'b>,
        renderer: &Renderer,
        viewport: &Rectangle,
        translation: Vector,
    ) -> Option<overlay::Element<'b, Message, Theme, Renderer>> {
        let inner = layout.children().next().unwrap();
        self.content.as_widget_mut().overlay(
            &mut tree.children[0],
            inner,
            renderer,
            viewport,
            translation,
        )
    }
}

pub fn tagged<'a, Message: 'a, Theme: 'a, Renderer: iced::advanced::Renderer + 'a>(
    content: impl Into<Element<'a, Message, Theme, Renderer>>,
    tag: &ControlTag,
) -> Element<'a, Message, Theme, Renderer> {
    Element::new(Tagged {
        content: content.into(),
        marks: vec![(tag.clone(), None)],
        scope: None,
        covers: false,
    })
}

pub fn marked<'a, Message: 'a, Theme: 'a, Renderer: iced::advanced::Renderer + 'a>(
    content: impl Into<Element<'a, Message, Theme, Renderer>>,
    marks: Vec<(ControlTag, Rectangle)>,
) -> Element<'a, Message, Theme, Renderer> {
    let marks = marks.into_iter().map(|(tag, part)| (tag, Some(part))).collect();
    Element::new(Tagged { content: content.into(), marks, scope: None, covers: false })
}

pub fn with_tag<'a, Message: 'a, Theme: 'a, Renderer: iced::advanced::Renderer + 'a>(
    content: impl Into<Element<'a, Message, Theme, Renderer>>,
    tag: Option<ControlTag>,
) -> Element<'a, Message, Theme, Renderer> {
    match tag {
        Some(tag) => tagged(content, &tag),
        None => content.into(),
    }
}

pub fn pressable<
    'a,
    Message: Pressable + 'a,
    Theme: 'a,
    Renderer: iced::advanced::Renderer + 'a,
>(
    content: impl Into<Element<'a, Message, Theme, Renderer>>,
    message: &Message,
    gesture: Gesture,
) -> Element<'a, Message, Theme, Renderer> {
    with_tag(content, message.control().map(|tag| tag.by(gesture)))
}

pub struct Press<Message> {
    pub message: Option<Message>,
    pub tag: Option<ControlTag>,
}

impl<Message: Pressable> Press<Message> {
    pub fn when(enabled: bool, message: Message, reason: &'static str) -> Self {
        let tag = message.control().map(|tag| tag.blocked((!enabled).then_some(reason)));
        Self { message: enabled.then_some(message), tag }
    }
}

impl<Message: Pressable> From<Option<Message>> for Press<Message> {
    fn from(message: Option<Message>) -> Self {
        let tag = message.as_ref().and_then(Pressable::control);
        Self { message, tag }
    }
}

pub fn pressing<'a, Message: Clone + Pressable + 'a>(
    button: iced::widget::Button<'a, Message>,
    press: impl Into<Press<Message>>,
) -> Element<'a, Message> {
    let Press { message, tag } = press.into();
    with_tag(button.on_press_maybe(message), tag)
}

pub fn scoped<'a, Message: 'a, Theme: 'a, Renderer: iced::advanced::Renderer + 'a>(
    surface: &'static str,
    content: impl Into<Element<'a, Message, Theme, Renderer>>,
) -> Element<'a, Message, Theme, Renderer> {
    Element::new(Tagged {
        content: content.into(),
        marks: Vec::new(),
        scope: Some(surface),
        covers: false,
    })
}

pub fn covering<'a, Message: 'a, Theme: 'a, Renderer: iced::advanced::Renderer + 'a>(
    content: impl Into<Element<'a, Message, Theme, Renderer>>,
) -> Element<'a, Message, Theme, Renderer> {
    Element::new(Tagged { content: content.into(), marks: Vec::new(), scope: None, covers: true })
}

#[derive(Debug, Clone, PartialEq)]
pub struct Probed {
    pub surface: String,
    pub function: String,
    pub instance: String,
    pub reason: Option<String>,
    pub gesture: Gesture,
    pub bounds: Rectangle,
    pub visible: bool,
    pub covered: bool,
    pub viewport: Option<Rectangle>,
}

#[derive(Default)]
pub struct ControlProbe {
    found: Vec<Probed>,
    offset: Vector,
    clip: Option<Rectangle>,
    pending: Option<(Vector, Rectangle)>,
    scope: Option<&'static str>,
    entering: Option<&'static str>,
}

impl ControlProbe {
    #[cfg(test)]
    pub fn found(self) -> Vec<Probed> {
        self.found
    }

    fn record(&mut self, tag: &ControlTag, bounds: Rectangle) {
        let Some(surface) = tag.surface.or(self.scope) else {
            return;
        };
        let bounds = bounds - self.offset;
        let visible = self.clip.is_none_or(|clip| clip.contains(bounds.center()));
        self.found.push(Probed {
            surface: surface.to_owned(),
            function: tag.function.clone(),
            instance: tag.instance.clone(),
            reason: tag.reason.map(str::to_owned),
            gesture: tag.gesture,
            bounds,
            visible,
            covered: false,
            viewport: self.clip,
        });
    }

    fn enter(&mut self) -> (Vector, Option<Rectangle>, Option<&'static str>) {
        let saved = (self.offset, self.clip, self.scope);
        if let Some(surface) = self.entering.take() {
            self.scope = Some(surface);
        }
        if let Some((translation, viewport)) = self.pending.take() {
            let viewport = viewport - self.offset;
            self.clip = Some(
                self.clip.map_or(viewport, |clip| clip.intersection(&viewport).unwrap_or_default()),
            );
            self.offset += translation;
        }
        saved
    }
}

pub trait ProbeOutput: Sized {
    fn outcome(probe: &ControlProbe) -> Outcome<Self>;
}

impl ProbeOutput for () {
    fn outcome(_probe: &ControlProbe) -> Outcome<Self> {
        Outcome::None
    }
}

impl ProbeOutput for Vec<Probed> {
    fn outcome(probe: &ControlProbe) -> Outcome<Self> {
        Outcome::Some(probe.found.clone())
    }
}

impl<T: ProbeOutput + Send> Operation<T> for ControlProbe {
    fn traverse(&mut self, operate: &mut dyn FnMut(&mut dyn Operation<T>)) {
        let (offset, clip, scope) = self.enter();
        operate(self);
        self.offset = offset;
        self.clip = clip;
        self.scope = scope;
    }

    fn container(&mut self, _id: Option<&Id>, _bounds: Rectangle) {
        self.pending = None;
    }

    fn custom(&mut self, _id: Option<&Id>, bounds: Rectangle, state: &mut dyn Any) {
        self.pending = None;
        if let Some(tag) = state.downcast_ref::<ControlTag>() {
            self.record(tag, bounds);
        }
        if let Some(Scope(surface)) = state.downcast_ref::<Scope>() {
            self.entering = Some(surface);
        }
        if state.downcast_ref::<Cover>().is_some() {
            let cover = bounds - self.offset;
            for item in &mut self.found {
                let under = cover.contains(item.bounds.center());
                item.covered |= under;
                item.visible &= !under;
            }
        }
    }

    fn scrollable(
        &mut self,
        _id: Option<&Id>,
        bounds: Rectangle,
        _content_bounds: Rectangle,
        translation: Vector,
        _state: &mut dyn Scrollable,
    ) {
        self.pending = Some((translation, bounds));
    }

    fn finish(&self) -> Outcome<T> {
        T::outcome(self)
    }
}
