//! Bounded lab experiment. Real Rig inbox + restart; no providers or tool runners.
use rig_ecs::{prelude::*, session_log::SessionStore};
use rig_memory::MemoryStore;
use rig_core::tool::CancelScope;
use serde_json::{Value, json};

// One immutable evidence catalogue and one owned decision per topic in this
// pilot. The host knows the mapping from receipt to native worker and brief.
const OWNER: &str = "inventor";
const MAX_REVISION: u32 = 2;

#[derive(Resource, Reflect, Default, Clone, Debug, PartialEq)]
#[reflect(Resource, Saved)]
struct Decision {
    topic: String,
    revision: u32,
    premise: String,
    owner: String,
    candidate: String,
    receipt: String,
    stopped: bool,
    escalation: String,
}

#[derive(Clone, Copy)]
enum Fact {
    Open(&'static str),
    Claim(&'static str),
    Submit(u32, &'static str, &'static str),
    Check(u32, &'static str, &'static str, &'static str),
    Counterexample(u32, &'static str),
    Stop,
}
use Fact::*;

impl Decision {
    fn pending(&self) -> bool {
        !self.stopped && self.escalation.is_empty() && self.revision > 0 && self.receipt.is_empty()
    }

    fn apply(&mut self, fact: Fact) -> Option<String> {
        if self.stopped || !self.escalation.is_empty() {
            return None;
        }
        match fact {
            Stop => self.stopped = true,
            Open(topic) if self.revision == 0 && !topic.is_empty() => {
                self.topic = topic.into();
                self.revision = 1;
                self.premise = format!("{topic}1");
            }
            Claim(owner) if self.pending() && self.owner.is_empty() && !owner.is_empty() => {
                self.owner = owner.into();
            }
            Submit(v, owner, candidate)
                if self.pending() && v == self.revision && self.owner == owner && !owner.is_empty()
                    && !candidate.is_empty() && self.candidate.is_empty() =>
            {
                self.candidate = candidate.into();
            }
            Check(v, candidate, "success", evidence)
                if self.pending() && v == self.revision && !evidence.is_empty()
                    && !candidate.is_empty() && candidate == self.candidate =>
            {
                self.receipt = evidence.into();
            }
            Counterexample(v, evidence)
                if v == self.revision && v > 0 && !evidence.is_empty() && evidence != self.premise =>
            {
                self.receipt.clear();
                self.candidate.clear();
                if v >= MAX_REVISION || self.owner.is_empty() {
                    self.escalation = evidence.into();
                    return None;
                }
                self.premise = evidence.into();
                self.revision += 1;
                return Some(format!("{}:{}:{}:{}", self.owner, self.topic, self.revision, self.premise));
            }
            _ => {}
        }
        None
    }
}

#[derive(Resource, Default)]
struct Batch(Vec<Fact>);

#[derive(Resource, Default)]
struct Dependents(CancelScope);

struct Lab;
impl Plugin for Lab {
    fn build(&self, app: &mut App) {
        app.register_type::<Decision>()
            .init_resource::<Decision>()
            .init_resource::<Batch>()
            .init_resource::<Dependents>()
            .add_systems(PreUpdate, route);
    }
}

fn route(
    mut input: ResMut<Batch>,
    mut state: ResMut<Decision>,
    recipient: Single<Entity, With<Agent>>,
    children: Res<Dependents>,
    mut commands: Commands,
) {
    if state.stopped || !state.escalation.is_empty() {
        children.0.cancel(CancelReason::ParentEnded);
    }
    if input.0.is_empty() {
        return;
    }
    let opening = state.revision == 0;
    let mut wake = None;
    for fact in input.0.drain(..) {
        if let Some(note) = state.apply(fact) {
            wake = Some(note);
        }
    }
    if opening && state.revision > 0 {
        // A saved resource alone need not start a new Rig session.
        commands.trigger(Deliver::new(*recipient, state.topic.clone(), DeliveryMode::Inform)
            .with_author(Author::plugin("session-open")).literal());
    }
    if state.stopped || !state.escalation.is_empty() {
        children.0.cancel(CancelReason::ParentEnded);
    }
    // Stop wins even over a new issue in the same frame. The application
    // cannot accept a late result for any stopped child of this obligation.
    if let Some(note) = wake.filter(|_| state.pending() && state.candidate.is_empty()) {
        commands.trigger(Deliver::new(*recipient, note, DeliveryMode::Inform)
            .with_author(Author::plugin("lab")).literal());
    }
}

fn start(store: &MemoryStore) -> App {
    let mut app = App::new();
    app.add_plugins((AgentPlugin, SessionLogPlugin, Lab))
        .insert_resource(SessionStore::new(store.clone()));
    app.finish();
    app.update();
    app
}

fn send(app: &mut App, facts: &[Fact]) {
    app.world_mut().resource_mut::<Batch>().0.extend_from_slice(facts);
    app.update();
    app.update();
}

fn state(app: &App) -> Decision {
    app.world().resource::<Decision>().clone()
}

fn received(app: &mut App) -> Vec<String> {
    let mut query = app.world_mut().query_filtered::<&Conversation, With<Agent>>();
    let conversation = query.single(app.world()).unwrap();
    conversation.entries().filter(|e| e.author == Some(&Author::plugin("lab")))
        .map(|e| e.message.rag_text().unwrap().lines().last().unwrap().to_owned()).collect()
}

fn resume(app: App, store: &MemoryStore) -> App {
    let mut app = app;
    let before = (state(&app), received(&mut app));
    drop(app);
    let mut restored = start(store);
    assert_eq!(before, (state(&restored), received(&mut restored)));
    restored
}

fn seed(topic: &'static str) -> [Fact; 4] {
    [Open(topic), Claim(OWNER), Submit(1, OWNER, "p1"), Check(1, "p1", "success", "initial")]
}

fn trial(topic: &'static str, evidence: &'static str) -> Value {
    let store = MemoryStore::default();
    let mut app = start(&store);
    send(&mut app, &seed(topic));
    assert_eq!(state(&app).receipt, "initial");
    let mut app = resume(app, &store);
    send(&mut app, &[Counterexample(1, evidence); 20]);
    let mut app = resume(app, &store);
    let receipt = format!("inventor:{topic}:2:{evidence}");
    assert_eq!(received(&mut app), [receipt.clone()]);
    assert!(state(&app).pending());
    send(&mut app, &[
        Claim("other"), Submit(2, "other", "intruder"),
        Check(1, "p1", "success", "late"), Counterexample(1, evidence),
    ]);
    assert!(state(&app).candidate.is_empty() && state(&app).pending());
    // The update is a protocol fixture, not a claimed human/model response.
    send(&mut app, &[Submit(2, OWNER, "p2")]);
    for bad in [
        Check(2, "p2", "cancelled", "x"), Check(2, "p2", "skipped", "x"),
        Check(2, "p1", "success", "stale"), Check(2, "p2", "success", ""),
    ] {
        send(&mut app, &[bad]);
        assert!(state(&app).pending());
    }
    send(&mut app, &[Check(2, "p2", "success", "checked")]);
    let mut app = resume(app, &store);
    let closed = state(&app);
    assert_eq!(closed.receipt, "checked");
    assert!(!closed.pending());
    for _ in 0..32 {
        app.update();
    }
    assert_eq!(closed, state(&app));
    assert_eq!(received(&mut app), [receipt.clone()]);
    assert_eq!(app.world_mut().query::<&Turn>().iter(app.world()).count(), 0);
    let delivered = received(&mut app);
    json!({"topic": topic, "release": delivered[0], "restores": 3, "quiet_frames": 32,
           "revision": closed.revision, "duplicate_burst": 20, "invalid_checks": 4})
}

fn stop_trial() {
    let store = MemoryStore::default();
    let mut app = start(&store);
    send(&mut app, &seed("S"));
    let child = app.world().resource::<Dependents>().0.token();
    assert!(!child.is_cancelled());
    send(&mut app, &[Counterexample(1, "S2"), Stop]);
    assert!(child.is_cancelled());
    let mut app = resume(app, &store);
    let stopped = state(&app);
    assert!(stopped.stopped && !stopped.pending());
    send(&mut app, &[Submit(2, OWNER, "p2"), Check(2, "p2", "success", "late")]);
    assert_eq!(state(&app), stopped);
    assert!(received(&mut app).is_empty());
    assert_eq!(app.world_mut().query::<&Turn>().iter(app.world()).count(), 0);
    assert!(app.world().resource::<Dependents>().0.token().is_cancelled());
}

fn adversarial() {
    let store = MemoryStore::default();
    let mut app = start(&store);
    send(&mut app, &[Open("T"), Claim("first"), Claim("second"), Submit(1, "second", "wrong")]);
    assert!(state(&app).candidate.is_empty());
    send(&mut app, &[Submit(1, "first", "p1")]);
    // No result received: retain the outstanding check, never turn silence into success.
    let mut app = resume(app, &store);
    assert!(state(&app).pending());
    send(&mut app, &[Counterexample(1, "T2"), Check(1, "p1", "success", "late")]);
    assert_eq!(received(&mut app), ["first:T:2:T2"]);
    send(&mut app, &[Submit(2, "first", "p2"), Check(1, "p2", "success", "old")]);
    // A check for the wrong revision must not close the current candidate,
    // even when the name matches. Inspect the restored recipient, not a clone.
    let mut app = resume(app, &store);
    let current = state(&app);
    assert_eq!(current.candidate, "p2");
    assert!(current.pending(), "stale check accepted after restore");
    assert_eq!(received(&mut app), ["first:T:2:T2"]);
    send(&mut app, &[Check(2, "p2", "success", "ok"), Counterexample(2, "T3")]);
    let app = resume(app, &store);
    let exhausted = state(&app);
    assert!(exhausted.receipt.is_empty() && exhausted.escalation == "T3");
    assert!(!exhausted.pending());
}

fn main() {
    adversarial();
    stop_trial();
    let trials = [trial("M", "M2"), trial("R", "R2")];
    println!("{}", json!({"sha": std::env::var("GITHUB_SHA").unwrap(), "trials": trials}));
}
