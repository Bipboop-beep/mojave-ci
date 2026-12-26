//! Fix state installed by the host before the game starts its threads.

use crate::Engine;
use std::any::{Any, TypeId};
use std::collections::HashMap;
use std::sync::Arc;

/// The host installs this lock-free slot before starting game threads. Both versions of
/// LoadFaceGenModel must release the part lock early only with the matching model-map fix.
#[derive(Default)]
pub struct PartLockBeforeFaceGen;

/// The way the sun light goes when it is turned to the sky's discs: from the sky, the sun root's
/// local place (three `float`s' bits) and the disc's brightness (a `float`'s bits); `None` keeps
/// the exe's vector.
pub type SunLightTurn = fn(&Engine, u32, &[u32; 3], u32) -> Option<[f32; 3]>;

/// Port-added, not in the original: the seam both versions of `Sun::Update` (`00641830`) ask for
/// the light's way. The host fills this lock-free slot before starting game threads
/// (`engine::sky_sun::want_light_from_sky`); empty, the light is the exe's.
#[derive(Default)]
pub struct SunLightSeam {
    turn: std::sync::OnceLock<SunLightTurn>,
}

impl SunLightSeam {
    /// Fills the slot; a second call keeps the first function.
    pub fn set(&self, turn: SunLightTurn) {
        let _ = self.turn.set(turn);
    }

    /// The function the host set.
    pub fn get(&self) -> Option<SunLightTurn> {
        self.turn.get().copied()
    }
}

/// Each thread engine gets its own map pointing to the same fix state.
#[derive(Clone, Default)]
pub(crate) struct FixSlots(HashMap<TypeId, Arc<dyn Any + Send + Sync>>);

impl Engine {
    /// Install a shared slot on first use, before thread engines copy the map.
    pub fn ext_free<T: Default + Send + Sync + 'static>(&mut self) -> &T {
        let after_start = self.real.is_some();
        self.fix_slots
            .0
            .entry(TypeId::of::<T>())
            .or_insert_with(|| {
                debug_assert!(!after_start, "a fix slot made after real threads started");
                Arc::new(T::default())
            })
            .downcast_ref::<T>()
            .expect("a slot holds the type it is keyed by")
    }

    /// Look up a fix without installing it.
    pub fn ext_get<T: 'static>(&self) -> Option<&T> {
        self.fix_slots.0.get(&TypeId::of::<T>())?.downcast_ref()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicU32, Ordering};

    #[test]
    fn thread_engines_share_installed_fixes_only() {
        let mut main = Engine::new();
        let mut thread = Engine::new();
        assert!(main.ext_get::<AtomicU32>().is_none());
        main.ext_free::<AtomicU32>().store(3, Ordering::Relaxed);
        thread.fix_slots = main.fix_slots.clone();
        let flags = thread.ext_get::<AtomicU32>().unwrap();
        assert_eq!(flags.load(Ordering::Relaxed), 3);
        flags.store(4, Ordering::Relaxed);
        assert_eq!(main.ext_free::<AtomicU32>().load(Ordering::Relaxed), 4);
        main.ext_free::<PartLockBeforeFaceGen>();
        assert!(thread.ext_get::<PartLockBeforeFaceGen>().is_none());
    }
}
