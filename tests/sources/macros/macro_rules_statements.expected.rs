// A block with only a repetition, a statement or an item keeps its braces: without them, it may not
// expand to an expression
macro_rules! m {
    ($i:item, $s:stmt, $e:expr, $($b:tt)*) => {
        match x {
            A => {
                $($b)*
            }
            B => {
                $s
            }
            C => {
                $i
            }
            D => $e,
        }
        a(|| { $($b)* });
        a(|| { $s });
        a(|| $e);
    };
}
