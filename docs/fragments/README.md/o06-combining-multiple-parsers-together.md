### Combine parsers

Use [`construct!`](src/docs2/compose_basic_construct.md) or annotate your type with `#[derive(Bpaf)]` and `#[bpaf(...)]`. Every field parser must succeed to construct a struct. An [enum](src/docs2/derive_basic_enum.md) selects one alternative. For choices built at runtime, [`choice_with`](src/engine/parser.rs) lets you set the error message for an empty list.

Use [`adjacent`](src/docs2/adjacent_struct_4.md) on a group to keep related arguments together, for example when parsing multiple values or [chaining commands](src/docs2/adjacent_command.md). A regular adjacent group may skip over unrelated input to find its block. [`start_adjacent`](src/engine/structs.rs) requires the block to start at the current position with no unparsed items to its left.
