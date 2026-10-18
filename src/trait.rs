use crate::prelude::*;

pub trait Ctx: Clone + Send + Sync + 'static {
	type State: Clone;

	fn state() -> Self::State;
}

#[derive(Debug, Clone, Default)]
pub struct C;

#[derive(Debug, Clone, Default)]
pub struct S;

impl Ctx for C {
	type State = S;

	fn state() -> Self::State {
		S
	}
}

pub trait EventSink<E>: Send + Sync + 'static {
	fn send(&self, event: E);
}

pub trait ReceivesEvents {
	fn try_recv(&mut self) -> Option<event::Event>;
}

pub trait SendsEvents {
	fn send(&self, event: event::Event);
}
