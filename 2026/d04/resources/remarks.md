# The problem

> What's the shortest possible pattern that match a given barcode ?

A barcode is string that can contain colors (r.o.y.g.b.v) and wildcards (?)

A pattern must contain every distinct color present in a barcode to be valid
A barcode made with 3 distinct colors can only be matched with a pattern containing those three colors
A barcode cannot be shorter than a matching pattern

A pattern can match a code using only the colors of the code

## Length of valid patterns

The minimum length is the number of distinct colors in it's associated code or one if the code only has wildcards
The maximum length is the length of it's associated code

## Example

> ??bg?v??

valid colors are b.g.v

shortest matching patterns is bvbg

## Graph theroy

we can build a graph using colors as nodes
traversing breadth first will let us find shortest matching patterns
counting edges that make up a solution will give us the pattern size
