// No `;` before edition 2024: it could change when the temporaries of the expression are dropped
fn f() {
    for x in xs { g(x) }
    loop { g(); break }
}
