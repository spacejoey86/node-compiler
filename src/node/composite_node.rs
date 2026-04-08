use crate::node::{Node, SequenceOfBytes};

pub struct CompositeNode {
    internal_nodes: Vec<InternalNode>,
    output_connections: Vec<Connection>,
}

pub struct InternalNode {
    node: Node,
    input_connections: Vec<Connection>,
}

struct Connection {
    node_index: usize,
    output_index: usize,
}

impl CompositeNode {
    pub fn eval(&self, inputs: Vec<SequenceOfBytes>) -> Vec<SequenceOfBytes> {
        // modify instructions. "choose a data structure to store/look up intermediate values by their connection indexes"?
        let mut intermediate_values = vec![inputs];
        for internal_node in self.internal_nodes.iter() {
            let inputs: Vec<SequenceOfBytes> = internal_node
                .input_connections
                .iter()
                .map(|connection| {
                    intermediate_values[connection.node_index][connection.output_index].clone()
                })
                .collect();
            let outputs = internal_node.node.eval(inputs);
            intermediate_values.push(outputs)
        }

        // add this step to instructions:
        return self
            .output_connections
            .iter()
            .map(|connection| {
                intermediate_values[connection.node_index][connection.output_index].clone()
            })
            .collect();
    }

    pub fn empty() -> Self {
        return Self {
            internal_nodes: vec![],
            output_connections: vec![],
        };
    }

    pub fn add_node(mut self, node: Node, input_connections: Vec<(usize, usize)>) -> Self {
        let length = self.internal_nodes.len();
        self.internal_nodes.push(InternalNode {
            node,
            input_connections: input_connections
                .into_iter()
                .map(|(node_index, output_index)| {
                    assert!(node_index <= length);
                    Connection {
                        node_index,
                        output_index,
                    }
                })
                .collect(),
        });
        self
    }

    pub fn add_output(mut self, node_index: usize, output_index: usize) -> Self {
        // outputs can be connected to anything while remaining a DAG
        self.output_connections.push(Connection {
            node_index,
            output_index,
        });
        self
    }
}
