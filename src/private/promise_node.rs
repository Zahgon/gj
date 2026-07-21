
#![allow(dead_code)]

use std::rc::{Rc, Weak};
use std::cell::RefCell;
use std::result::Result;
use Promise;
use private::{Event, EventDropper, GuardedEventHandle, OnReadyEvent, PromiseNode};

pub struct Transform<T, E, E1, DepT, Func>
    where Func: FnOnce(Result<DepT, E>) -> Result<T, E1>
{
    dependency: Box<PromiseNode<DepT, E>>,
    func: Func,
}

impl<T, E, E1, DepT, Func> Transform<T, E, E1, DepT, Func>
    where Func: FnOnce(Result<DepT, E>) -> Result<T, E1>
{
    pub fn new(dependency: Box<PromiseNode<DepT, E>>,
               func: Func)
               -> Transform<T, E, E1, DepT, Func> { panic!("STUB: not implemented") }
}

impl<T, E, E1, DepT, Func> PromiseNode<T, E1> for Transform<T, E, E1, DepT, Func>
    where Func: FnOnce(Result<DepT, E>) -> Result<T, E1>
{
    fn on_ready(&mut self, event: GuardedEventHandle) { panic!("STUB: not implemented") }
    fn get(self: Box<Self>) -> Result<T, E1> { panic!("STUB: not implemented") }
}

pub struct Immediate<T, E> {
    result: Result<T, E>,
}

impl<T, E> Immediate<T, E> {
    pub fn new(result: Result<T, E>) -> Immediate<T, E> { panic!("STUB: not implemented") }
}

impl<T, E> PromiseNode<T, E> for Immediate<T, E> {
    fn on_ready(&mut self, event: GuardedEventHandle) { panic!("STUB: not implemented") }
    fn get(self: Box<Self>) -> Result<T, E> { panic!("STUB: not implemented") }
}

pub struct NeverDone<T, E> {
    phantom_data: ::std::marker::PhantomData<Result<T, E>>,
}

impl<T, E> NeverDone<T, E> {
    pub fn new() -> NeverDone<T, E> { panic!("STUB: not implemented") }
}

impl<T, E> PromiseNode<T, E> for NeverDone<T, E> {
    fn on_ready(&mut self, _event: GuardedEventHandle) { panic!("STUB: not implemented") }
    fn get(self: Box<Self>) -> Result<T, E> { panic!("STUB: not implemented") }
}

pub enum ChainState<T, E>
    where T: 'static,
          E: 'static
{
    Step1(Box<PromiseNode<Promise<T, E>, E>>,
          Option<GuardedEventHandle>,
          Option<Weak<RefCell<ChainState<T, E>>>>),
    Step2(Box<PromiseNode<T, E>>, Option<Weak<RefCell<ChainState<T, E>>>>),
    Step3, 
}

pub struct ChainEvent<T, E>
    where T: 'static,
          E: 'static
{
    state: Rc<RefCell<ChainState<T, E>>>,
}

impl<T, E> Event for ChainEvent<T, E> {
    fn fire(&mut self) { panic!("STUB: not implemented") }
}

pub struct Chain<T, E>
    where T: 'static,
          E: 'static
{
    state: Rc<RefCell<ChainState<T, E>>>,
    dropper: EventDropper,
}

impl<T, E> Chain<T, E> {
    pub fn new(mut inner: Box<PromiseNode<Promise<T, E>, E>>) -> Chain<T, E> { panic!("STUB: not implemented") }
}

impl<T, E> PromiseNode<T, E> for Chain<T, E> {
    fn on_ready(&mut self, event: GuardedEventHandle) { panic!("STUB: not implemented") }
    fn get(self: Box<Self>) -> Result<T, E> { panic!("STUB: not implemented") }
    fn set_self_pointer(&mut self, chain_state: Weak<RefCell<ChainState<T, E>>>) { panic!("STUB: not implemented") }
}

struct ArrayJoinBranch<T, E>
    where T: 'static,
          E: 'static
{
    index: usize,
    state: Weak<RefCell<ArrayJoinState<T, E>>>,
}

impl<T, E> Event for ArrayJoinBranch<T, E> {
    fn fire(&mut self) { panic!("STUB: not implemented") }
}

enum ArrayBranchStage<T, E>
    where T: 'static,
          E: 'static
{
    Uninit,
    Waiting(Box<PromiseNode<T, E>>, EventDropper),
    Done(T),
}

enum ArrayJoinStage<T, E>
    where T: 'static,
          E: 'static
{
    Uninit,
    Active(Vec<ArrayBranchStage<T, E>>),
    Cancelled(E),
}

struct ArrayJoinState<T, E>
    where T: 'static,
          E: 'static
{
    count_left: usize,
    on_ready_event: OnReadyEvent,
    stage: ArrayJoinStage<T, E>,
}

pub struct ArrayJoin<T, E>
    where T: 'static,
          E: 'static
{
    state: Rc<RefCell<ArrayJoinState<T, E>>>,
}

impl<T, E> ArrayJoin<T, E> {
    pub fn new<I>(promises: I) -> ArrayJoin<T, E>
        where I: Iterator<Item = Promise<T, E>>
    { panic!("STUB: not implemented") }
}

impl<T, E> PromiseNode<Vec<T>, E> for ArrayJoin<T, E> {
    fn on_ready(&mut self, event: GuardedEventHandle) { panic!("STUB: not implemented") }
    fn get(self: Box<Self>) -> Result<Vec<T>, E> { panic!("STUB: not implemented") }
}

enum ExclusiveJoinSide {
    Left,
    Right,
}

struct ExclusiveJoinBranch<T, E> {
    state: Rc<RefCell<ExclusiveJoinState<T, E>>>,
    side: ExclusiveJoinSide,
}

impl<T, E> Event for ExclusiveJoinBranch<T, E> {
    fn fire(&mut self) { panic!("STUB: not implemented") }
}

struct ExclusiveJoinState<T, E> {
    on_ready_event: OnReadyEvent,
    left: Option<(Box<PromiseNode<T, E>>, EventDropper)>,
    right: Option<(Box<PromiseNode<T, E>>, EventDropper)>,
}

pub struct ExclusiveJoin<T, E>
    where T: 'static,
          E: 'static
{
    state: Rc<RefCell<ExclusiveJoinState<T, E>>>,
}

impl<T, E> ExclusiveJoin<T, E> {
    pub fn new(mut left: Box<PromiseNode<T, E>>,
               mut right: Box<PromiseNode<T, E>>)
               -> ExclusiveJoin<T, E> { panic!("STUB: not implemented") }
}

impl<T, E> PromiseNode<T, E> for ExclusiveJoin<T, E> {
    fn on_ready(&mut self, event: GuardedEventHandle) { panic!("STUB: not implemented") }
    fn get(self: Box<Self>) -> Result<T, E> { panic!("STUB: not implemented") }
}

enum ForkHubStage<T, E>
    where T: 'static + Clone,
          E: 'static + Clone
{
    Uninitialized,
    Waiting(Box<PromiseNode<T, E>>),
    Done(Result<T, E>),
}

struct ForkHubState<T, E>
    where T: 'static + Clone,
          E: 'static + Clone
{
    branches: Vec<::std::rc::Weak<RefCell<OnReadyEvent>>>,
    stage: ForkHubStage<T, E>,
}

pub struct ForkHub<T, E>
    where T: 'static + Clone,
          E: 'static + Clone
{
    state: Rc<RefCell<ForkHubState<T, E>>>,
    dropper: EventDropper,
}

impl<T, E> ForkHub<T, E>
    where T: 'static + Clone,
          E: 'static + Clone
{
    pub fn new(mut inner: Box<PromiseNode<T, E>>) -> ForkHub<T, E> { panic!("STUB: not implemented") }

    pub fn add_branch(hub: &Rc<RefCell<ForkHub<T, E>>>) -> Promise<T, E> { panic!("STUB: not implemented") }
}

pub struct ForkEvent<T, E>
    where T: 'static + Clone,
          E: 'static + Clone
{
    state: Rc<RefCell<ForkHubState<T, E>>>,
}

impl<T, E> Event for ForkEvent<T, E>
    where T: 'static + Clone,
          E: 'static + Clone
{
    fn fire(&mut self) { panic!("STUB: not implemented") }
}

pub struct ForkBranch<T, E>
    where T: 'static + Clone,
          E: 'static + Clone
{
    hub: Rc<RefCell<ForkHub<T, E>>>,
    on_ready_event: Rc<RefCell<OnReadyEvent>>,
}

impl<T, E> PromiseNode<T, E> for ForkBranch<T, E>
    where T: Clone,
          E: Clone
{
    fn on_ready(&mut self, event: GuardedEventHandle) { panic!("STUB: not implemented") }
    fn get(self: Box<Self>) -> Result<T, E> { panic!("STUB: not implemented") }
}
