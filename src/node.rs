pub mod composite_node;
pub mod meta_node;

use composite_node::CompositeNode;

use crate::node::meta_node::MetaNode;

pub type SequenceOfBytes = Box<[u8]>;

pub enum Node {
    Composite(CompositeNode),
    Literal(SequenceOfBytes),
    Meta(MetaNode),
}

impl Node {
    pub fn eval(&self, inputs: Vec<SequenceOfBytes>) -> Vec<SequenceOfBytes> {
        match self {
            Node::Composite(composite_node) => composite_node.eval(inputs),
            Node::Literal(sequence) => vec![sequence.clone()],
            Node::Meta(meta) => meta.eval(inputs),
        }
    }
}
