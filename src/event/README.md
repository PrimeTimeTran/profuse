I’d treat this as a shared event protocol, not a shared crate containing every event used by every project.

The key distinction is between types that define the messaging infrastructure and types that define a particular application’s domain. Your `EventKind` currently mixes both.

For example:

- `DaemonStarted`, `ApiError`, `CommandExecuted` — potentially shared infrastructure events.
- `FileCreated`, `FileModified`, `IndexUpdated` — Estate/VFS domain events, reusable only if other projects share that domain.
- `Sdlc(SdlcEvent)` — a feature-specific event family.
- `Navigate(ViewType)` — a UI-specific concern.
- `Inode` — a type whose ownership depends on whether it's a universal identifier or an Estate-specific filesystem concept.

## 1. Split the protocol into layers

I'd organize it something like this:

`common` / `core`

Shared primitives, IDs, errors, serialization utilities

`event-protocol`

Envelope, event metadata, routing, correlation IDs

`estate-events`

VFS, indexing, daemon, filesystem lifecycle

`sdlc-events`

Intent, spec, plan, build, QA, agent lifecycle

Application crates

Compose and consume the event families they actually need

The important part is that `event-protocol` should not need to import `SdlcEvent`, `ViewType`, or every other application's types.

## 2. Use a generic event envelope

Rather than making one giant enum the center of your messaging system, separate the message's transport structure from its payload.

```
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EventEnvelope<T> {
	pub id: EventId,
	pub source: String,
	pub payload: T,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EventId(pub String);
```

Then each domain defines its own event type:

```
// estate-events

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum EstateEvent {
	DaemonStarted,
	DaemonStopped,
	FileCreated {
		inode: Inode,
		path: String,
	},
	FileModified {
		inode: Inode,
		path: String,
	},
	FileDeleted {
		inode: Inode,
		path: String,
	},
	IndexUpdated {
		files_changed: u64,
	},
}
```

```
// sdlc-events

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum SdlcEvent {
	StageStarted { stage: String },
	StageCompleted { stage: String },
	StageFailed { stage: String, error: String },
}
```

Usage:

```
let event = EventEnvelope {
	id: EventId("event-123".into()),
	source: "estate-daemon".into(),
	payload: EstateEvent::DaemonStarted,
};
```

Now the SDLC crate can evolve its events without changing the Estate event enum, and vice versa.

One caveat: the generic envelope is a Rust type-level abstraction. If messages cross a process boundary, serialize them using a stable, explicit wire format rather than expecting the receiver to infer `T`.

## 3. If you need one bus for every event, use a tagged protocol

You may still want a single daemon event bus that can carry events from multiple domains. In that case, create a thin top-level enum that composes domain events:

```
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "domain", content = "event")]
pub enum AppEvent {
	Estate(EstateEvent),
	Sdlc(SdlcEvent),
}
```

This is a good composition point for an application or daemon crate. It doesn't have to live in your universal shared crate.

If you later want third-party projects to publish events without modifying `AppEvent`, use a type-erased or dynamically tagged message representation instead, such as:

```
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DynamicEvent {
	pub domain: String,
	pub name: String,
	pub version: u32,
	pub payload: serde_json::Value,
}
```

That trades compile-time type safety for extensibility. I'd only use it where independently developed producers and consumers genuinely need to interoperate.

## 4. What belongs where?

| Type                              | Suggested owner                                                            |
| --------------------------------- | -------------------------------------------------------------------------- |
| `EventId`, `CorrelationId`        | `common` or `event-protocol`                                               |
| Event envelope and metadata       | `event-protocol`                                                           |
| `ApiError`                        | Shared only if its meaning and wire representation are genuinely universal |
| `CommandExecuted`                 | Shared protocol or the command subsystem                                   |
| `DaemonStarted` / `DaemonStopped` | Daemon-specific event crate                                                |
| `FileCreated` / `FileModified`    | Estate/VFS domain                                                          |
| `Inode`                           | Shared filesystem crate if multiple consumers need the same semantics      |
| `SdlcEvent`                       | SDLC domain crate                                                          |
| `Navigate(ViewType)`              | UI/application crate                                                       |

One subtle point: avoid putting `ViewType` into a shared protocol just because multiple screens use it. Navigation is usually an application concern, not an infrastructure concern.

## 5. Avoid conflicts by designing explicit boundaries

I'd follow these rules:

1. One owner per domain type. Don't redefine `Inode` or `SdlcEvent` independently in multiple crates.
2. No upward dependencies. The common crate must not depend on Estate, SDLC, Tauri, or a particular UI.
3. Use domain namespaces. `EstateEvent::FileCreated` and `SdlcEvent::StageStarted` are naturally distinct.
4. Version public wire formats. If different processes or independently updated applications communicate, add protocol/version information and define compatibility behavior.
5. Keep transport separate from business events. Connection established, message rejected, and serialization failed are different concerns from file modified or build completed.

### My recommendation for your project

Given your goal of a shared crate like lodash, I'd start with three crates:

- `estate-common` — genuinely universal primitives and utilities.
- `estate-events` — event envelope, IDs, and the stable messaging protocol.
- `estate` (or your application/domain crates) — `EstateEvent`, `SdlcEvent`, `ViewType`, and the composed events each application needs.

If the SDLC subsystem becomes reusable independently, promote its events into a dedicated `sdlc-events` crate then.

The rule of thumb: share the machinery for moving and describing events; let each subsystem own the meaning of its events. That gives you reuse without forcing unrelated projects to coordinate every time an enum changes.
