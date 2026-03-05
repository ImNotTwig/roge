use std::rc::Rc;

use crate::id;

#[derive(Clone)]
pub struct Item {
    pub cursed: bool,
    pub id: Rc<id::Id>,
}
