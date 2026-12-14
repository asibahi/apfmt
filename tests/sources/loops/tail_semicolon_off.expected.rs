// `trailing_semicolon = false`: the last expression of a loop body keeps or lacks its `;` as in the
// source
fn f() {
    for x in xs {
        g(x)
    }
    for x in xs {
        g(x);
    }
}
