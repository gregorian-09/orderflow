//! Exact comparisons for immutable native owner parameters, without allocations.
pub(crate) trait ConfigurationField {
    fn same_configuration(&self, other: &Self) -> bool;
}
impl ConfigurationField for usize {
    fn same_configuration(&self, other: &Self) -> bool {
        self == other
    }
}
impl ConfigurationField for i64 {
    fn same_configuration(&self, other: &Self) -> bool {
        self == other
    }
}
impl ConfigurationField for f64 {
    fn same_configuration(&self, other: &Self) -> bool {
        self.to_bits() == other.to_bits()
    }
}
impl ConfigurationField for crate::ClassifierWeights {
    fn same_configuration(&self, other: &Self) -> bool {
        self.tick_weight.to_bits() == other.tick_weight.to_bits()
            && self.quote_weight.to_bits() == other.quote_weight.to_bits()
            && self.lee_ready_weight.to_bits() == other.lee_ready_weight.to_bits()
    }
}
