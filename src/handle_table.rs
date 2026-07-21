
use std::collections::binary_heap::BinaryHeap;
use std::ops::{Index, IndexMut};

#[derive(PartialEq, Eq, Copy, Clone, Hash)]
pub struct Handle {
    pub val: usize,
}

impl ::std::cmp::Ord for Handle {
    fn cmp(&self, other: &Handle) -> ::std::cmp::Ordering { panic!("STUB: not implemented") }
}

impl ::std::cmp::PartialOrd for Handle {
    fn partial_cmp(&self, other: &Handle) -> Option<::std::cmp::Ordering> { panic!("STUB: not implemented") }
}

pub struct HandleTable<T> {
    slots: Vec<Option<T>>,
    num_active: usize,
    
    free_ids: BinaryHeap<Handle>,
}

impl<T> HandleTable<T> {
    pub fn new() -> HandleTable<T> { panic!("STUB: not implemented") }

    pub fn remove(&mut self, handle: Handle) -> Option<T> { panic!("STUB: not implemented") }

    pub fn push(&mut self, val: T) -> Handle { panic!("STUB: not implemented") }

    pub fn len(&self) -> usize { panic!("STUB: not implemented") }
}

impl<T> Index<Handle> for HandleTable<T> {
    type Output = T;

    fn index<'a>(&'a self, idx: Handle) -> &'a T { panic!("STUB: not implemented") }
}

impl<T> IndexMut<Handle> for HandleTable<T> {
    fn index_mut<'a>(&'a mut self, idx: Handle) -> &'a mut T { panic!("STUB: not implemented") }
}
