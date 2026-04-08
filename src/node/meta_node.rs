use crate::node::SequenceOfBytes;

pub struct MetaNode {}

impl MetaNode {
    pub fn eval(&self, input: Vec<SequenceOfBytes>) -> Vec<SequenceOfBytes> {
        let mut tape: Vec<u8> = vec![0];
        let mut head: usize = 0;
        let instructions = input[0].clone();
        let mut instruction_pointer: usize = 0;
        let mut input = input[1].clone().into_vec();
        input.reverse();
        let mut output: Vec<u8> = vec![];

        while instruction_pointer < instructions.len() {
            match instructions[instruction_pointer] {
                b'>' => {
                    head += 1;
                    if head == tape.len() {
                        tape.push(0);
                    }
                }
                b'<' => {
                    if head == 0 {
                        panic!("brainfuck interpreter head went below 0")
                    }
                    head -= 1
                }
                b'+' => tape[head] = tape[head].wrapping_add(1),
                b'-' => tape[head] = tape[head].wrapping_sub(1),
                b'.' => output.push(tape[head]),
                b',' => match input.pop() {
                    None => panic!("brainfuck interpreter ran out of input"),
                    Some(val) => tape[head] = val,
                },
                b'[' => {
                    if tape[head] == 0 {
                        let mut nest_counter = 1;
                        while nest_counter > 0 {
                            instruction_pointer += 1;
                            if instruction_pointer == instructions.len() {
                                panic!("brainfuck interpreter unmatched opening bracket")
                            }
                            match instructions[instruction_pointer] {
                                b'[' => nest_counter += 1,
                                b']' => nest_counter -= 1,
                                _ => {}
                            }
                        }
                    }
                }
                b']' => {
                    if tape[head] != 0 {
                        let mut nest_counter = 1;
                        while nest_counter > 0 {
                            if instruction_pointer == 0 {
                                panic!("brainfuck interpreter unmatched closing bracket")
                            }
                            instruction_pointer -= 1;
                            match instructions[instruction_pointer] {
                                b']' => nest_counter += 1,
                                b'[' => nest_counter -= 1,
                                _ => {}
                            }
                        }
                    }
                }
                _ => {}
            }
            instruction_pointer += 1;
        }

        return vec![Box::new(output).into_boxed_slice()];
    }
}
