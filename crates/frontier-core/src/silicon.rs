pub use frontier_data::silicon_data::{
    CANONICAL_CIRCUITS, CircuitDomain, CircuitEvaluation, CircuitPin, LogicGateType,
    RedstoneBlockNode, RedstoneNodeType, SiliconCircuit, SiliconGateKind, TruthTableRow,
    get_silicon_circuit,
};
use std::collections::BTreeMap;

pub fn canonical_circuits() -> &'static [SiliconCircuit] {
    &CANONICAL_CIRCUITS
}

pub fn evaluate_circuit(id: &str, inputs: &BTreeMap<String, bool>) -> Option<CircuitEvaluation> {
    frontier_data::silicon_data::evaluate_circuit(id, inputs)
}
