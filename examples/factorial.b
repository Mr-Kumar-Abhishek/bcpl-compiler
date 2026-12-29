// 1967 BCPL recursive factorial using -> and WRITEF
LET fact(n) = n <= 1 -> 1, n * fact(n - 1)

FOR i = 1 TO 6 DO $(
    WRITEF("fact(%N) = %N*N", i, fact(i))
$)
