/* BCPL VEC allocation, v!i indexing, @x address-of, and VALOF/RESULTIS */
LET v = VEC 4
FOR i = 0 TO 4 DO v!i := (i + 1) * 10

LET sum = VALOF $(
    LET acc = 0
    FOR i = 0 TO 4 DO acc := acc + v!i
    RESULTIS acc
$)

LET p = @sum
WRITEF("sum=%N, !p=%N*N", sum, !p)
