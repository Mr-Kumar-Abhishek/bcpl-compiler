// BCPL SWITCHON / CASE / DEFAULT / TEST-THEN-OR
LET classify(n) BE $(
    SWITCHON n INTO $(
        CASE 1: WRITES("one")
        CASE 2: WRITES("two")
        DEFAULT: TEST n REM 2 = 0 THEN WRITES("even") OR WRITES("odd")
    $)
    NEWLINE()
$)

FOR i = 1 TO 5 DO classify(i)
