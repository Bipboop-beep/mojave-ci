use engine_core::typed::diff::Diff;

pub trait Configure {
    fn with(self, configure: impl FnOnce(Diff) -> Diff) -> Diff;
}

impl Configure for Diff {
    fn with(self, configure: impl FnOnce(Diff) -> Diff) -> Diff {
        configure(self)
    }
}
