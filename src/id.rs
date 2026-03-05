use std::{
    collections::HashSet,
    rc::{Rc, Weak},
};

#[derive(Clone, Eq, Hash, PartialEq, Debug)]
pub struct Id(u64);

#[derive(Clone)]
pub struct IdGenerator {
    pub ids: HashSet<Rc<Id>>,
}
impl IdGenerator {
    pub fn new() -> Self {
        Self {
            ids: HashSet::new(),
        }
    }

    pub fn gen_new_unique(&mut self) -> Rc<Id> {
        let mut id = Rc::new(Id(std::random::random(..)));
        while !self.ids.insert(Rc::clone(&id)) {
            id = Rc::new(Id(std::random::random(..)));
        }
        id
    }

    pub fn cleanup(&mut self) {
        self.ids.retain(|i| Rc::strong_count(i) > 1);
    }
}
