
use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::result::Result;
use private::{promise_node, BoolEvent, PromiseAndFulfillerHub, PromiseAndFulfillerWrapper,
              EVENT_LOOP, with_current_event_loop, PromiseNode};

#[macro_export]
macro_rules! pry {
    ($expr:expr) => (match $expr {
        ::std::result::Result::Ok(val) => val,
        ::std::result::Result::Err(err) => {
            return $crate::Promise::err(::std::convert::From::from(err))
        }
    })
}

mod private;
mod handle_table;

#[must_use]
pub struct Promise<T, E>
    where T: 'static,
          E: 'static
{
    node: Box<PromiseNode<T, E>>,
}

impl<T, E> Promise<T, E> {
    
    pub fn ok(value: T) -> Promise<T, E> { panic!("STUB: not implemented") }

    pub fn err(error: E) -> Promise<T, E> { panic!("STUB: not implemented") }

    pub fn never_done() -> Promise<T, E> { panic!("STUB: not implemented") }

    pub fn and_fulfiller() -> (Promise<T, E>, PromiseFulfiller<T, E>)
        where E: FulfillerDropped
    { panic!("STUB: not implemented") }

    pub fn then_else<F, T1, E1>(self, func: F) -> Promise<T1, E1>
        where F: 'static,
              F: FnOnce(Result<T, E>) -> Promise<T1, E1>
    { panic!("STUB: not implemented") }

    pub fn then<F, T1>(self, func: F) -> Promise<T1, E>
        where F: 'static,
              F: FnOnce(T) -> Promise<T1, E>
    { panic!("STUB: not implemented") }

    pub fn map_else<F, T1, E1>(self, func: F) -> Promise<T1, E1>
        where F: 'static,
              F: FnOnce(Result<T, E>) -> Result<T1, E1>
    { panic!("STUB: not implemented") }

    pub fn map<F, R>(self, func: F) -> Promise<R, E>
        where F: 'static,
              F: FnOnce(T) -> Result<R, E>,
              R: 'static
    { panic!("STUB: not implemented") }

    pub fn map_err<E1, F>(self, func: F) -> Promise<T, E1>
        where F: 'static,
              F: FnOnce(E) -> E1
    { panic!("STUB: not implemented") }

    pub fn lift<E1>(self) -> Promise<T, E1>
        where E: Into<E1>
    { panic!("STUB: not implemented") }

    pub fn exclusive_join(self, other: Promise<T, E>) -> Promise<T, E> { panic!("STUB: not implemented") }

    pub fn all<I>(promises: I) -> Promise<Vec<T>, E>
        where I: Iterator<Item = Promise<T, E>>
    { panic!("STUB: not implemented") }

    pub fn fork(self) -> ForkedPromise<T, E>
        where T: Clone,
              E: Clone
    { panic!("STUB: not implemented") }

    pub fn attach<U>(self, value: U) -> Promise<T, E>
        where U: 'static
    { panic!("STUB: not implemented") }

    pub fn eagerly_evaluate(self) -> Promise<T, E> { panic!("STUB: not implemented") }

    pub fn wait<E1>(mut self,
                    wait_scope: &WaitScope,
                    event_source: &mut EventPort<E1>)
                    -> Result<T, E>
        where E: From<E1>
    { panic!("STUB: not implemented") }
}

pub struct WaitScope(::std::marker::PhantomData<*mut u8>); 

pub struct ForkedPromise<T, E>
    where T: 'static + Clone,
          E: 'static + Clone
{
    hub: Rc<RefCell<promise_node::ForkHub<T, E>>>,
}

impl<T, E> ForkedPromise<T, E>
    where T: 'static + Clone,
          E: 'static + Clone
{
    fn new(inner: Promise<T, E>) -> ForkedPromise<T, E> { panic!("STUB: not implemented") }

    pub fn add_branch(&mut self) -> Promise<T, E> { panic!("STUB: not implemented") }
}

pub trait EventPort<E> {
    
    fn wait(&mut self) -> Result<(), E>;
}

pub struct ClosedEventPort<E: Clone>(pub E);

impl<E: Clone> EventPort<E> for ClosedEventPort<E> {
    fn wait(&mut self) -> Result<(), E> { panic!("STUB: not implemented") }
}

pub struct EventLoop {
    
    _last_runnable_state: bool,
    events: RefCell<handle_table::HandleTable<private::EventNode>>,
    head: private::EventHandle,
    tail: Cell<private::EventHandle>,
    depth_first_insertion_point: Cell<private::EventHandle>,
    currently_firing: Cell<Option<private::EventHandle>>,
    to_destroy: Cell<Option<private::EventHandle>>,
}

impl EventLoop {
    
    pub fn top_level<R, F>(main: F) -> R
        where F: FnOnce(&WaitScope) -> R
    { panic!("STUB: not implemented") }

    fn arm_depth_first(&self, event_handle: private::EventHandle) { panic!("STUB: not implemented") }

    fn arm_breadth_first(&self, event_handle: private::EventHandle) { panic!("STUB: not implemented") }

    fn turn(&self) -> bool { panic!("STUB: not implemented") }
}

pub trait FulfillerDropped {
    fn fulfiller_dropped() -> Self;
}

pub struct PromiseFulfiller<T, E>
    where T: 'static,
          E: 'static + FulfillerDropped
{
    hub: Rc<RefCell<private::PromiseAndFulfillerHub<T, E>>>,
    done: bool,
}

impl<T, E> PromiseFulfiller<T, E>
    where T: 'static,
          E: 'static + FulfillerDropped
{
    pub fn fulfill(mut self, value: T) { panic!("STUB: not implemented") }

    pub fn reject(mut self, error: E) { panic!("STUB: not implemented") }

    pub fn resolve(mut self, result: Result<T, E>) { panic!("STUB: not implemented") }
}

impl<T, E> Drop for PromiseFulfiller<T, E>
    where T: 'static,
          E: 'static + FulfillerDropped
{
    fn drop(&mut self) { panic!("STUB: not implemented") }
}

impl FulfillerDropped for () {
    fn fulfiller_dropped() -> () { panic!("STUB: not implemented") }
}

impl FulfillerDropped for ::std::io::Error {
    fn fulfiller_dropped() -> ::std::io::Error { panic!("STUB: not implemented") }
}

pub struct TaskSet<T, E>
    where T: 'static,
          E: 'static
{
    task_set_impl: private::TaskSetImpl<T, E>,
}

impl<T, E> TaskSet<T, E> {
    pub fn new(reaper: Box<TaskReaper<T, E>>) -> TaskSet<T, E> { panic!("STUB: not implemented") }

    pub fn add(&mut self, promise: Promise<T, E>) { panic!("STUB: not implemented") }
}

pub trait TaskReaper<T, E>
    where T: 'static,
          E: 'static
{
    fn task_succeeded(&mut self, _value: T) { panic!("STUB: not implemented") }
    fn task_failed(&mut self, error: E);
}
