
use std::cell::{Cell, RefCell};
use std::rc::{Rc, Weak};
use std::collections::HashMap;
use std::result::Result;
use handle_table::Handle;
use {EventLoop, TaskReaper};

pub mod promise_node;

thread_local!(pub static EVENT_LOOP: RefCell<Option<EventLoop>> = RefCell::new(None));

pub fn with_current_event_loop<F, R>(f: F) -> R
    where F: FnOnce(&EventLoop) -> R
{ panic!("STUB: not implemented") }

pub trait PromiseNode<T, E> {
    
    fn on_ready(&mut self, event: GuardedEventHandle);

    fn set_self_pointer(&mut self, _self_ptr: Weak<RefCell<promise_node::ChainState<T, E>>>) { panic!("STUB: not implemented") }
    fn get(self: Box<Self>) -> Result<T, E>;
}

pub trait Event {
    fn fire(&mut self);
}

#[derive(PartialEq, Eq, Copy, Clone, Hash)]
pub struct EventHandle(pub Handle);

pub struct GuardedEventHandle {
    event_handle: EventHandle,
    still_valid: Rc<Cell<bool>>,
}

impl Clone for GuardedEventHandle {
    fn clone(&self) -> GuardedEventHandle { panic!("STUB: not implemented") }
}

impl GuardedEventHandle {
    pub fn new() -> (GuardedEventHandle, EventDropper) { panic!("STUB: not implemented") }

    pub fn set(&self, event: Box<Event>) { panic!("STUB: not implemented") }

    pub fn arm_breadth_first(self) { panic!("STUB: not implemented") }

    pub fn arm_depth_first(self) { panic!("STUB: not implemented") }
}

pub struct EventNode {
    pub event: Option<Box<Event>>,
    pub next: Option<EventHandle>,
    pub prev: Option<EventHandle>,
}

pub struct EventDropper {
    guarded_event_handle: GuardedEventHandle,
}

impl Drop for EventDropper {
    fn drop(&mut self) { panic!("STUB: not implemented") }
}

pub struct BoolEvent {
    fired: ::std::rc::Rc<::std::cell::Cell<bool>>,
}

impl BoolEvent {
    pub fn new(fired: ::std::rc::Rc<::std::cell::Cell<bool>>) -> BoolEvent { panic!("STUB: not implemented") }
}

impl Event for BoolEvent {
    fn fire(&mut self) { panic!("STUB: not implemented") }
}

pub enum OnReadyEvent {
    Empty,
    AlreadyReady,
    Full(GuardedEventHandle),
}

impl OnReadyEvent {
    fn is_already_ready(&self) -> bool { panic!("STUB: not implemented") }

    fn is_empty(&self) -> bool { panic!("STUB: not implemented") }

    fn init(&mut self, new_event: GuardedEventHandle) { panic!("STUB: not implemented") }

    fn arm(&mut self) { panic!("STUB: not implemented") }
}

pub struct PromiseAndFulfillerHub<T, E>
    where T: 'static,
          E: 'static
{
    result: Option<Result<T, E>>,
    on_ready_event: OnReadyEvent,
}

impl<T, E> PromiseAndFulfillerHub<T, E> {
    pub fn new() -> PromiseAndFulfillerHub<T, E> { panic!("STUB: not implemented") }
}

impl<T, E> PromiseAndFulfillerHub<T, E> {
    pub fn resolve(&mut self, result: Result<T, E>) { panic!("STUB: not implemented") }
}

pub struct PromiseAndFulfillerWrapper<T, E>
    where T: 'static,
          E: 'static
{
    hub: ::std::rc::Rc<::std::cell::RefCell<PromiseAndFulfillerHub<T, E>>>,
}

impl<T, E> PromiseAndFulfillerWrapper<T, E> {
    pub fn new(hub: ::std::rc::Rc<::std::cell::RefCell<PromiseAndFulfillerHub<T, E>>>)
               -> PromiseAndFulfillerWrapper<T, E> { panic!("STUB: not implemented") }
}

impl<T, E> Drop for PromiseAndFulfillerWrapper<T, E> {
    fn drop(&mut self) { panic!("STUB: not implemented") }
}

impl<T, E> PromiseNode<T, E> for PromiseAndFulfillerWrapper<T, E> {
    fn on_ready(&mut self, event: GuardedEventHandle) { panic!("STUB: not implemented") }
    fn get(self: Box<Self>) -> Result<T, E> { panic!("STUB: not implemented") }
}

pub struct TaskSetImpl<T, E>
    where T: 'static,
          E: 'static
{
    reaper: Rc<RefCell<Box<TaskReaper<T, E>>>>,
    tasks: Rc<RefCell<HashMap<EventHandle, EventDropper>>>,
}

impl<T, E> TaskSetImpl<T, E> {
    pub fn new(reaper: Box<TaskReaper<T, E>>) -> TaskSetImpl<T, E> { panic!("STUB: not implemented") }

    pub fn add(&self, mut node: Box<PromiseNode<T, E>>) { panic!("STUB: not implemented") }
}

pub struct Task<T, E>
    where T: 'static,
          E: 'static
{
    weak_reaper: Weak<RefCell<Box<TaskReaper<T, E>>>>,
    weak_tasks: Weak<RefCell<HashMap<EventHandle, EventDropper>>>,
    node: Option<Box<PromiseNode<T, E>>>,
    event_handle: GuardedEventHandle,
}

impl<T, E> Event for Task<T, E> {
    fn fire(&mut self) { panic!("STUB: not implemented") }
}
