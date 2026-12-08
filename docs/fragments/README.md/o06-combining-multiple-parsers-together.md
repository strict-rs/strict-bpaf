### Combining multiple parsers together

Once you have parsers for all the primitive fields figured out you can start combining them
together to produce a parser for a final result - data type you designed in the step one.
For derive API you apply annotations to data types with `#[derive(Bpaf)`\] and `#[bpaf(..)]`,
with combinatoric API you use [`construct!`][__link45] macro.

All fields in a struct needs to be successfully parsed in order for the parser to succeed
and only one variant from enum will consume its values at a time.

You can use the [`adjacent`][__link46] annotation to parse multiple flags as an adjacent group allowing for
more unusual scenarios such as multiple value arguments or chained commands, or [`start_adjacent`][__link47]
for a left-anchored group that must begin at the current position with nothing unparsed to its
left.
