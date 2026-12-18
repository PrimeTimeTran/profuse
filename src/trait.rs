use crate::prelude::*;

pub trait Ctx: Clone + Send + Sync + 'static {
	type State: Clone;
	fn state() -> Self::State;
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

#[derive(Debug, Clone, Default)]
pub struct C;

impl Ctx for C {
	type State = S;

	fn state() -> Self::State {
		S
	}
}

#[derive(Debug, Clone, Default)]
pub struct S;
