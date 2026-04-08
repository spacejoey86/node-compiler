I have designed a simple node compiler, and made these instructions for you to follow in your programming language of choice.
When you start using it, you will probably find some features you wish it had.
Perhaps you can design a simple way of adding another useful feature, and share with the community.

Start off with a Node type
There are two types of node, *composite* and *built in*
Therefore the Node type should probably be an interface/abstract base class, or a tagged union

Composite nodes contain other nodes, Store these internal nodes in a list.
each internal node contains a Node
each internal node should also have a list of its input connections.
Storing just the input connections enforces that each input is connected to at most one output
Composite nodes also have outputs. Represent these by a list of connections
A connection is an index into the list of internal nodes, and an index for the output within that node
	I chose to represent the node's inputs as index 0, followed by index 1 being the first internal node.
	if you want to allow inputs to be disconnected **in this representation**, you could use an option/maybe type, or a nullable type
A composite node is a DAG, and it will make evaluation easier to store the internal nodes in topological order
Therefore, the first index in a connection should be strictly less than the index of the node containing the connection

the Node type needs an eval function
I decided to input a list of sequences of bytes, and return a list of sequences of bytes
Now you will implement this function for each type of node

Write a function to evaluate a composite node
Create a data structure to store intermediate values. You will want to be able to look up/store a value from a connection.
store the node's inputs.
Evaluate each internal node
- look up its inputs in the intermediate values
- pass those inputs to the node's eval function
- push the outputs to the list of intermediate values
Look up the outputs in the intermediate values, and return them.
See that by representing nodes in topological order, this function was very simple.

One of the built in nodes is the literal node.
The literal node contains a sequence of bytes
When evaluated, it outputs this sequence. It has no inputs

To simplify the meta system (without losing any power), I choose to have a built in node "eval"
This has an input for some bytecode, and runs it. This keeps everything as pure nodes, and avoids needing separate compilation modes/meta node types
I don't have a good specification for a bytecode and interpreter, but this is mostly separate from the rest of the design.
It should have some way of taking inputs and returning outputs.

Now we need some way of constructing these nodes.
I found that I can simply create the values directly in the source code of my node compiler. This is a very quick and simple way of testing/using your new node compiler.
I wrote some helper functions to make this easier, see this example:
```rust
fn main() {
let node_graph = CompositeNode::empty()
	.add_node(literal_sequence(b",[->++<]>."),
	          vec![]) // list of connections
	.add_node(literal_sequence(b"\x05"),
	          vec![])
	.add_node(brainfuck(),
              vec![(1, 0), (2, 0)])
	.add_output(3, 0);

println!("{:?}", node_graph.eval(vec![]))
}
```

Congratulations, you have a working node compiler!
Now you can go write some nodes, and discuss about what new features you want, and how to add them.
I'd also love to chat with you - tell me what you thought of this document, any improvements, cool things you made, etc.
Note that I've put a lot of time into this design and document, engagement will really help my motivation.
