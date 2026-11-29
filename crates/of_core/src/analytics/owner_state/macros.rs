//! Explicit field lists freeze the version-one wire contract independently of declarations.
//!
//! It contains the implementation helpers for this module responsibility. The file is grouped under
//! `crates/of_core/src/analytics/owner_state` beside `codec`, `configuration`; the enclosing
//! directory separates this responsibility from adjacent module concerns.

macro_rules! field_codec {
    ($type:ident { $($field:ident : $field_type:ty),+ $(,)? }) => {
        impl $crate::owner_state::codec::Field for $type {
            const MIN_BYTES: usize = 0 $(+ <$field_type as $crate::owner_state::codec::Field>::MIN_BYTES)+;
            fn encode(&self, out: &mut $crate::owner_state::codec::Encoder) -> Result<(), $crate::AnalyticsOwnerStateError> {
                $(let field: &$field_type = &self.$field; $crate::owner_state::codec::Field::encode(field, out)?;)+ Ok(())
            }
            fn decode(input: &mut $crate::owner_state::codec::Decoder<'_>) -> Result<Self, $crate::AnalyticsOwnerStateError> {
                $(let $field: $field_type = input.value()?;)+
                Ok(Self { $($field,)+ })
            }
        }
    };
}
pub(crate) use field_codec;

macro_rules! owner_codec {
    ($type:ident, $kind:ident, { $($field:ident : $field_type:ty => $role:ident),+ $(,)? }, $validate:expr, $prepare:expr) => {
        $crate::owner_state::field_codec!($type { $($field: $field_type),+ });
        impl $crate::owner_state::Owner for $type {
            const KIND: $crate::AnalyticsOwnerKind = $crate::AnalyticsOwnerKind::$kind;
            fn validate(&self, limits: $crate::AnalyticsOwnerStateLimits) -> Result<(), $crate::AnalyticsOwnerStateError> { ($validate)(self, limits) }
            fn prepare(&mut self, budget: &mut $crate::AnalyticsOwnerStateBudget) -> Result<(), $crate::AnalyticsOwnerStateError> { ($prepare)(self, budget) }
        }
        impl $crate::owner_state::sealed::Sealed for $type {}
        impl $crate::AnalyticsOwnerCheckpoint for $type {
            const OWNER_KIND: $crate::AnalyticsOwnerKind = $crate::AnalyticsOwnerKind::$kind;
            fn same_owner_configuration(&self, configured: &Self) -> bool {
                let _ = configured;
                true $(&& $crate::owner_state::macros::configuration_field_eq!(self, configured, $field, $role))+
            }
            fn capture_owner_state(&self, limits: $crate::AnalyticsOwnerStateLimits) -> Result<$crate::AnalyticsOwnerState, $crate::AnalyticsOwnerStateError> { $crate::owner_state::capture(self, limits) }
            fn from_owner_state_with_budget(state: &$crate::AnalyticsOwnerState, budget: &mut $crate::AnalyticsOwnerStateBudget) -> Result<Self, $crate::AnalyticsOwnerStateError> { $crate::owner_state::reconstruct(state, budget) }
        }
        impl $crate::StateCheckpoint for $type {
            fn checkpoint(&self) -> Result<Vec<u8>, String> { $crate::owner_state::legacy_capture(self) }
            fn restore(&mut self, bytes: &[u8]) -> Result<(), String> { $crate::owner_state::legacy_restore(self, bytes) }
        }
    };
}
pub(crate) use owner_codec;

// Every schema field has an explicit role. Adding a native field requires a
// deliberate state/configuration decision as well as the existing wire review.
macro_rules! configuration_field_eq {
    ($value:expr, $configured:expr, $field:ident, state) => {
        true
    };
    ($value:expr, $configured:expr, $field:ident, configuration) => {
        $crate::owner_state::configuration::ConfigurationField::same_configuration(
            &$value.$field,
            &$configured.$field,
        )
    };
}
pub(crate) use configuration_field_eq;
