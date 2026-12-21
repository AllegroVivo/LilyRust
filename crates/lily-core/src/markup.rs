use std::rc::Rc;

/// Some formatted text.
#[derive(Clone, Debug, PartialEq)]
pub enum Markup {
    Text(Rc<str>),
    VCenter(Rc<Markup>),
}
