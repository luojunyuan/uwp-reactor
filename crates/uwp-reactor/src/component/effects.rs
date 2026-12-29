use std::any::Any;

use crate::declaration::Key;

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct EffectKey(pub(crate) Key);

impl From<Key> for EffectKey {
    fn from(value: Key) -> Self {
        Self(value)
    }
}

impl From<&str> for EffectKey {
    fn from(value: &str) -> Self {
        Self(value.into())
    }
}

impl From<String> for EffectKey {
    fn from(value: String) -> Self {
        Self(value.into())
    }
}

impl From<u64> for EffectKey {
    fn from(value: u64) -> Self {
        Self(value.into())
    }
}

impl From<usize> for EffectKey {
    fn from(value: usize) -> Self {
        Self(value.into())
    }
}

pub type EffectCleanup = Box<dyn FnOnce() + Send + 'static>;
type EffectSetup = Box<dyn FnOnce() -> Option<EffectCleanup> + Send + 'static>;

struct EffectRegistration {
    dependency: Box<dyn Any + Send>,
    equals: fn(&dyn Any, &dyn Any) -> bool,
    key: EffectKey,
    setup: EffectSetup,
}

pub(crate) struct EffectSlot {
    cleanup: Option<EffectCleanup>,
    dependency: Box<dyn Any + Send>,
    equals: fn(&dyn Any, &dyn Any) -> bool,
    key: EffectKey,
}

#[derive(Default)]
pub(crate) struct EffectDraft {
    registrations: Vec<EffectRegistration>,
}

impl EffectDraft {
    pub(crate) fn register<D>(
        &mut self,
        key: EffectKey,
        dependency: D,
        setup: impl FnOnce() -> Option<EffectCleanup> + Send + 'static,
    ) where
        D: PartialEq + Send + 'static,
    {
        assert!(
            self.registrations
                .iter()
                .all(|registration| registration.key != key),
            "effect declared more than once in a component view"
        );
        self.registrations.push(EffectRegistration {
            dependency: Box::new(dependency),
            equals: |left, right| {
                left.downcast_ref::<D>()
                    .zip(right.downcast_ref::<D>())
                    .is_some_and(|(left, right)| left == right)
            },
            key,
            setup: Box::new(setup),
        });
    }

    pub(crate) fn commit(self, slots: &mut Vec<EffectSlot>) {
        let mut previous = std::mem::take(slots);
        let mut next = Vec::with_capacity(self.registrations.len());
        for registration in self.registrations {
            let retained = previous
                .iter()
                .position(|slot| slot.key == registration.key)
                .and_then(|index| {
                    (previous[index].equals)(
                        previous[index].dependency.as_ref(),
                        registration.dependency.as_ref(),
                    )
                    .then(|| previous.remove(index))
                });
            if let Some(slot) = retained {
                next.push(slot);
                continue;
            }
            if let Some(index) = previous
                .iter()
                .position(|slot| slot.key == registration.key)
                && let Some(cleanup) = previous.remove(index).cleanup
            {
                cleanup();
            }
            next.push(EffectSlot {
                cleanup: (registration.setup)(),
                dependency: registration.dependency,
                equals: registration.equals,
                key: registration.key,
            });
        }
        cleanup_effects(&mut previous);
        *slots = next;
    }
}

pub(crate) fn cleanup_effects(effects: &mut [EffectSlot]) {
    for effect in effects.iter_mut().rev() {
        if let Some(cleanup) = effect.cleanup.take() {
            cleanup();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::{
        Arc,
        atomic::{AtomicUsize, Ordering},
    };

    #[test]
    fn effects_retain_dependencies_and_cleanup_replaced_slots() {
        let calls = Arc::new(AtomicUsize::new(0));
        let mut slots = Vec::new();
        let mut first = EffectDraft::default();
        let setup_calls = Arc::clone(&calls);
        let cleanup_source = Arc::clone(&calls);
        first.register("counter".into(), 1u32, move || {
            setup_calls.fetch_add(1, Ordering::SeqCst);
            let cleanup_calls = Arc::clone(&cleanup_source);
            Some(Box::new(move || {
                cleanup_calls.fetch_add(1, Ordering::SeqCst);
            }))
        });
        first.commit(&mut slots);
        assert_eq!(calls.load(Ordering::SeqCst), 1);

        let mut retained = EffectDraft::default();
        retained.register("counter".into(), 1u32, || None);
        retained.commit(&mut slots);
        assert_eq!(calls.load(Ordering::SeqCst), 1);

        let mut replaced = EffectDraft::default();
        replaced.register("counter".into(), 2u32, || None);
        replaced.commit(&mut slots);
        assert_eq!(calls.load(Ordering::SeqCst), 2);
        cleanup_effects(&mut slots);
    }
}
