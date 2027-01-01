use std::sync::atomic::AtomicU32;

/// Unique NodeId implementation for types that require a stable identifier
///
/// # Examples
///
///```
/// use lox::common::{NodeId, NodeIdGenerator};
///
/// pub struct AstNode {
///     pub node_id: NodeId,
/// }
///
/// impl AstNode {
///     pub fn new() -> Self {
///         static ID_GEN: NodeIdGenerator = NodeIdGenerator::new(0);
///         Self {
///             node_id: ID_GEN.next_id(),
///         }
///     }
/// }
///```
#[derive(Debug, Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct NodeId(u32);

pub struct NodeIdGenerator {
    current: AtomicU32,
}

impl NodeIdGenerator {
    pub const fn new(v: u32) -> Self {
        Self {
            current: AtomicU32::new(v),
        }
    }

    pub fn next_id(&self) -> NodeId {
        let id = self
            .current
            .fetch_add(1, std::sync::atomic::Ordering::Relaxed);

        NodeId(id)
    }
}
