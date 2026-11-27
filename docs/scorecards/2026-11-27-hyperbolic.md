# Scorecard 2026-11-27 (2): rule-local symbols, hyperbolic TrigReduce

Sample: `--stride 20 --limit 3 --threads 4 --mem-gb 7`, backtracking. Rule-local symbols (`Module` locals, `Sum` indices) get private names (a `Sum[..., {i, ...}]` replaced the user's `i`), and `ExpandTrigReduce` reduces `Sinh`/`Cosh` products as Mathematica's `TrigReduce` does (`Sinh[x]^2` to `(Cosh[2x] - 1)/2`). Previous (2026-11-27-bitset.md): 2604 correct (74.0%), 1118 optimal, 1 wrong, 508 budget. 33 budget and 22 unevaluated cases became correct; 12 correct cases became budget cases (near the 3 s limit).

3518 cases of the Rubi test suite, 3 s of CPU each (207s with 4 threads; 0 budget cases starved by the load ran again with a longer wall-clock limit).

| section | cases | correct | optimal | unverified | wrong | unevaluated | budget | error | parse |
|---|---|---|---|---|---|---|---|---|---|
| t_1_algebraic_functions/t_1_1_binomial_products | 700 | 618 (88.3%) | 310 | 37 | 0 | 3 | 42 | 0 | 0 |
| t_1_algebraic_functions/t_1_2_trinomial_products | 516 | 441 (85.5%) | 161 | 31 | 0 | 3 | 41 | 0 | 0 |
| t_1_algebraic_functions/t_1_3_miscellaneous | 69 | 62 (89.9%) | 30 | 2 | 0 | 2 | 3 | 0 | 0 |
| t_2_exponentials/t_2_1 | 5 | 5 (100.0%) | 2 | 0 | 0 | 0 | 0 | 0 | 0 |
| t_2_exponentials/t_2_2 | 5 | 3 (60.0%) | 0 | 0 | 0 | 2 | 0 | 0 | 0 |
| t_2_exponentials/t_2_3 | 39 | 35 (89.7%) | 27 | 0 | 0 | 4 | 0 | 0 | 0 |
| t_3_logarithms/t_3_1_2 | 9 | 9 (100.0%) | 8 | 0 | 0 | 0 | 0 | 0 | 0 |
| t_3_logarithms/t_3_1_4 | 23 | 19 (82.6%) | 11 | 1 | 0 | 2 | 1 | 0 | 0 |
| t_3_logarithms/t_3_1_5 | 12 | 12 (100.0%) | 6 | 0 | 0 | 0 | 0 | 0 | 0 |
| t_3_logarithms/t_3_2_1 | 16 | 11 (68.8%) | 6 | 0 | 0 | 5 | 0 | 0 | 0 |
| t_3_logarithms/t_3_2_2 | 13 | 13 (100.0%) | 11 | 0 | 0 | 0 | 0 | 0 | 0 |
| t_3_logarithms/t_3_2_3 | 6 | 6 (100.0%) | 5 | 0 | 0 | 0 | 0 | 0 | 0 |
| t_3_logarithms/t_3_3 | 27 | 20 (74.1%) | 10 | 0 | 0 | 5 | 2 | 0 | 0 |
| t_3_logarithms/t_3_4 | 32 | 26 (81.2%) | 15 | 0 | 0 | 3 | 3 | 0 | 0 |
| t_3_logarithms/t_3_5 | 16 | 15 (93.8%) | 9 | 0 | 0 | 0 | 1 | 0 | 0 |
| t_4_trig_functions/t_4_1_sine | 290 | 219 (75.5%) | 94 | 16 | 0 | 10 | 45 | 0 | 0 |
| t_4_trig_functions/t_4_2_cosine | 222 | 130 (58.6%) | 44 | 7 | 0 | 4 | 81 | 0 | 0 |
| t_4_trig_functions/t_4_3_tangent | 211 | 110 (52.1%) | 29 | 15 | 0 | 2 | 84 | 0 | 0 |
| t_4_trig_functions/t_4_4_cotangent | 18 | 13 (72.2%) | 3 | 0 | 0 | 1 | 4 | 0 | 0 |
| t_4_trig_functions/t_4_5_secant | 252 | 126 (50.0%) | 43 | 16 | 0 | 10 | 100 | 0 | 0 |
| t_4_trig_functions/t_4_6_cosecant | 15 | 12 (80.0%) | 5 | 1 | 0 | 0 | 2 | 0 | 0 |
| t_4_trig_functions/t_4_7_miscellaneous | 115 | 84 (73.0%) | 42 | 8 | 0 | 15 | 8 | 0 | 0 |
| t_5_inverse_trig_functions/t_5_1_inverse_sine | 70 | 46 (65.7%) | 28 | 7 | 0 | 12 | 5 | 0 | 0 |
| t_5_inverse_trig_functions/t_5_2_inverse_cosine | 19 | 15 (78.9%) | 5 | 0 | 0 | 4 | 0 | 0 | 0 |
| t_5_inverse_trig_functions/t_5_3_inverse_tangent | 106 | 53 (50.0%) | 15 | 10 | 0 | 30 | 13 | 0 | 0 |
| t_5_inverse_trig_functions/t_5_4_inverse_cotangent | 12 | 10 (83.3%) | 5 | 1 | 0 | 1 | 0 | 0 | 0 |
| t_5_inverse_trig_functions/t_5_5_inverse_secant | 11 | 8 (72.7%) | 2 | 0 | 0 | 2 | 1 | 0 | 0 |
| t_5_inverse_trig_functions/t_5_6_inverse_cosecant | 11 | 5 (45.5%) | 2 | 3 | 0 | 1 | 2 | 0 | 0 |
| t_6_hyperbolic_functions/t_6_1_hyperbolic_sine | 77 | 57 (74.0%) | 18 | 4 | 0 | 11 | 5 | 0 | 0 |
| t_6_hyperbolic_functions/t_6_2_hyperbolic_cosine | 41 | 30 (73.2%) | 11 | 3 | 0 | 5 | 3 | 0 | 0 |
| t_6_hyperbolic_functions/t_6_3_hyperbolic_tangent | 27 | 23 (85.2%) | 6 | 0 | 0 | 1 | 3 | 0 | 0 |
| t_6_hyperbolic_functions/t_6_4_hyperbolic_cotangent | 15 | 12 (80.0%) | 7 | 0 | 0 | 1 | 2 | 0 | 0 |
| t_6_hyperbolic_functions/t_6_5_hyperbolic_secant | 26 | 22 (84.6%) | 4 | 2 | 0 | 1 | 1 | 0 | 0 |
| t_6_hyperbolic_functions/t_6_6_hyperbolic_cosecant | 16 | 13 (81.2%) | 4 | 0 | 0 | 1 | 2 | 0 | 0 |
| t_6_hyperbolic_functions/t_6_7_miscellaneous | 52 | 44 (84.6%) | 20 | 1 | 0 | 7 | 0 | 0 | 0 |
| t_7_inverse_hyperbolic_functions/t_7_1_inverse_hyperbolic_sine | 57 | 46 (80.7%) | 23 | 1 | 0 | 5 | 5 | 0 | 0 |
| t_7_inverse_hyperbolic_functions/t_7_2_inverse_hyperbolic_cosine | 51 | 39 (76.5%) | 21 | 2 | 0 | 7 | 3 | 0 | 0 |
| t_7_inverse_hyperbolic_functions/t_7_3_inverse_hyperbolic_tangent | 131 | 111 (84.7%) | 43 | 3 | 0 | 10 | 7 | 0 | 0 |
| t_7_inverse_hyperbolic_functions/t_7_4_inverse_hyperbolic_cotangent | 62 | 54 (87.1%) | 27 | 3 | 0 | 2 | 3 | 0 | 0 |
| t_7_inverse_hyperbolic_functions/t_7_5_inverse_hyperbolic_secant | 15 | 9 (60.0%) | 3 | 0 | 0 | 2 | 4 | 0 | 0 |
| t_7_inverse_hyperbolic_functions/t_7_6_inverse_hyperbolic_cosecant | 12 | 7 (58.3%) | 2 | 0 | 0 | 2 | 3 | 0 | 0 |
| t_8_special_functions/t_8_1 | 16 | 14 (87.5%) | 3 | 0 | 0 | 2 | 0 | 0 | 0 |
| t_8_special_functions/t_8_10 | 3 | 0 (0.0%) | 0 | 0 | 0 | 0 | 0 | 0 | 3 |
| t_8_special_functions/t_8_2 | 11 | 6 (54.5%) | 0 | 0 | 0 | 5 | 0 | 0 | 0 |
| t_8_special_functions/t_8_3 | 10 | 7 (70.0%) | 2 | 0 | 0 | 2 | 1 | 0 | 0 |
| t_8_special_functions/t_8_4 | 7 | 6 (85.7%) | 2 | 0 | 0 | 1 | 0 | 0 | 0 |
| t_8_special_functions/t_8_5 | 7 | 5 (71.4%) | 1 | 0 | 0 | 1 | 1 | 0 | 0 |
| t_8_special_functions/t_8_6 | 11 | 9 (81.8%) | 5 | 0 | 0 | 2 | 0 | 0 | 0 |
| t_8_special_functions/t_8_7 | 1 | 1 (100.0%) | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| t_8_special_functions/t_8_8 | 10 | 8 (80.0%) | 3 | 2 | 0 | 0 | 0 | 0 | 0 |
| t_8_special_functions/t_8_9 | 20 | 0 (0.0%) | 0 | 0 | 0 | 0 | 0 | 0 | 20 |
| TOTAL | 3518 | 2649 (75.3%) | 1133 | 176 | 0 | 189 | 481 | 0 | 23 |
