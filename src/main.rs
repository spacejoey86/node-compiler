mod node;

use node::Node;
use node::composite_node::CompositeNode;

use node::meta_node::MetaNode;

fn main() {
    let node_graph = CompositeNode::empty()
        .add_node(Node::Literal(Box::new(b",[->++<]>.".to_owned())), vec![])
        .add_node(Node::Literal(Box::new(b"\x05".to_owned())), vec![])
        .add_node(Node::Meta(MetaNode {}), vec![(1, 0), (2, 0)])
        .add_output(3, 0);

    println!("{:?}", node_graph.eval(vec![]))
}
