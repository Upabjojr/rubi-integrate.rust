# Scorecard 2026-11-24: 40 utility functions, Expon[u, x, Min], RemoveContent

Sample: `--stride 20 --limit 3 --threads 4 --mem-gb 7`, backtracking (the default). Previous (2026-11-23-expand-gamma.md): 1247 correct (35.4%), 549 optimal, 346 unevaluated, 1700 budget. Rubi's first-rule-wins semantics (`--first-rule`) on the previous binary: 1162 correct (33.0%), 695 unevaluated. Two runs stopped at the 7 GB memory cap and resumed (`--resume`); the binary is the one before the Derivative patterns (7405 rules).

3518 cases of the Rubi test suite, 3 s of CPU each (2648s with 4 threads; 397 budget cases starved by the load ran again with a longer wall-clock limit).

| section | cases | correct | optimal | unverified | wrong | unevaluated | budget | error | parse |
|---|---|---|---|---|---|---|---|---|---|
| t_1_algebraic_functions/t_1_1_binomial_products | 700 | 341 (48.7%) | 157 | 85 | 0 | 6 | 268 | 0 | 0 |
| t_1_algebraic_functions/t_1_2_trinomial_products | 516 | 153 (29.7%) | 64 | 32 | 0 | 13 | 318 | 0 | 0 |
| t_1_algebraic_functions/t_1_3_miscellaneous | 69 | 29 (42.0%) | 13 | 5 | 0 | 6 | 29 | 0 | 0 |
| t_2_exponentials/t_2_1 | 5 | 4 (80.0%) | 2 | 0 | 0 | 0 | 1 | 0 | 0 |
| t_2_exponentials/t_2_2 | 5 | 2 (40.0%) | 0 | 0 | 0 | 2 | 1 | 0 | 0 |
| t_2_exponentials/t_2_3 | 39 | 32 (82.1%) | 23 | 1 | 0 | 4 | 2 | 0 | 0 |
| t_3_logarithms/t_3_1_2 | 9 | 9 (100.0%) | 8 | 0 | 0 | 0 | 0 | 0 | 0 |
| t_3_logarithms/t_3_1_4 | 23 | 8 (34.8%) | 6 | 2 | 0 | 2 | 11 | 0 | 0 |
| t_3_logarithms/t_3_1_5 | 12 | 8 (66.7%) | 3 | 0 | 1 | 0 | 3 | 0 | 0 |
| t_3_logarithms/t_3_2_1 | 16 | 6 (37.5%) | 4 | 0 | 0 | 4 | 6 | 0 | 0 |
| t_3_logarithms/t_3_2_2 | 13 | 4 (30.8%) | 4 | 0 | 0 | 0 | 9 | 0 | 0 |
| t_3_logarithms/t_3_2_3 | 6 | 2 (33.3%) | 1 | 0 | 0 | 0 | 4 | 0 | 0 |
| t_3_logarithms/t_3_3 | 27 | 10 (37.0%) | 3 | 0 | 0 | 3 | 14 | 0 | 0 |
| t_3_logarithms/t_3_4 | 32 | 14 (43.8%) | 9 | 0 | 0 | 4 | 14 | 0 | 0 |
| t_3_logarithms/t_3_5 | 16 | 11 (68.8%) | 10 | 0 | 0 | 1 | 4 | 0 | 0 |
| t_4_trig_functions/t_4_1_sine | 290 | 132 (45.5%) | 55 | 9 | 0 | 34 | 115 | 0 | 0 |
| t_4_trig_functions/t_4_2_cosine | 222 | 61 (27.5%) | 21 | 4 | 0 | 14 | 143 | 0 | 0 |
| t_4_trig_functions/t_4_3_tangent | 211 | 44 (20.9%) | 11 | 9 | 0 | 9 | 149 | 0 | 0 |
| t_4_trig_functions/t_4_4_cotangent | 18 | 8 (44.4%) | 3 | 0 | 0 | 1 | 9 | 0 | 0 |
| t_4_trig_functions/t_4_5_secant | 252 | 54 (21.4%) | 22 | 9 | 0 | 22 | 167 | 0 | 0 |
| t_4_trig_functions/t_4_6_cosecant | 15 | 10 (66.7%) | 5 | 1 | 0 | 2 | 2 | 0 | 0 |
| t_4_trig_functions/t_4_7_miscellaneous | 115 | 50 (43.5%) | 29 | 6 | 0 | 19 | 40 | 0 | 0 |
| t_5_inverse_trig_functions/t_5_1_inverse_sine | 70 | 19 (27.1%) | 12 | 4 | 0 | 14 | 33 | 0 | 0 |
| t_5_inverse_trig_functions/t_5_2_inverse_cosine | 19 | 10 (52.6%) | 3 | 0 | 0 | 4 | 5 | 0 | 0 |
| t_5_inverse_trig_functions/t_5_3_inverse_tangent | 106 | 30 (28.3%) | 9 | 1 | 0 | 27 | 48 | 0 | 0 |
| t_5_inverse_trig_functions/t_5_4_inverse_cotangent | 12 | 8 (66.7%) | 3 | 0 | 0 | 1 | 3 | 0 | 0 |
| t_5_inverse_trig_functions/t_5_5_inverse_secant | 11 | 3 (27.3%) | 1 | 1 | 0 | 1 | 6 | 0 | 0 |
| t_5_inverse_trig_functions/t_5_6_inverse_cosecant | 11 | 1 (9.1%) | 1 | 2 | 0 | 0 | 8 | 0 | 0 |
| t_6_hyperbolic_functions/t_6_1_hyperbolic_sine | 77 | 31 (40.3%) | 11 | 4 | 0 | 18 | 24 | 0 | 0 |
| t_6_hyperbolic_functions/t_6_2_hyperbolic_cosine | 41 | 22 (53.7%) | 7 | 2 | 0 | 11 | 6 | 0 | 0 |
| t_6_hyperbolic_functions/t_6_3_hyperbolic_tangent | 27 | 6 (22.2%) | 3 | 1 | 0 | 3 | 17 | 0 | 0 |
| t_6_hyperbolic_functions/t_6_4_hyperbolic_cotangent | 15 | 6 (40.0%) | 2 | 2 | 0 | 2 | 5 | 0 | 0 |
| t_6_hyperbolic_functions/t_6_5_hyperbolic_secant | 26 | 14 (53.8%) | 1 | 2 | 0 | 3 | 7 | 0 | 0 |
| t_6_hyperbolic_functions/t_6_6_hyperbolic_cosecant | 16 | 8 (50.0%) | 3 | 1 | 0 | 3 | 4 | 0 | 0 |
| t_6_hyperbolic_functions/t_6_7_miscellaneous | 52 | 29 (55.8%) | 16 | 1 | 0 | 16 | 6 | 0 | 0 |
| t_7_inverse_hyperbolic_functions/t_7_1_inverse_hyperbolic_sine | 57 | 15 (26.3%) | 7 | 1 | 0 | 12 | 29 | 0 | 0 |
| t_7_inverse_hyperbolic_functions/t_7_2_inverse_hyperbolic_cosine | 51 | 4 (7.8%) | 0 | 0 | 0 | 11 | 36 | 0 | 0 |
| t_7_inverse_hyperbolic_functions/t_7_3_inverse_hyperbolic_tangent | 131 | 41 (31.3%) | 17 | 7 | 0 | 15 | 68 | 0 | 0 |
| t_7_inverse_hyperbolic_functions/t_7_4_inverse_hyperbolic_cotangent | 62 | 18 (29.0%) | 5 | 1 | 0 | 13 | 30 | 0 | 0 |
| t_7_inverse_hyperbolic_functions/t_7_5_inverse_hyperbolic_secant | 15 | 7 (46.7%) | 4 | 0 | 0 | 1 | 7 | 0 | 0 |
| t_7_inverse_hyperbolic_functions/t_7_6_inverse_hyperbolic_cosecant | 12 | 4 (33.3%) | 2 | 0 | 0 | 1 | 7 | 0 | 0 |
| t_8_special_functions/t_8_1 | 16 | 13 (81.2%) | 2 | 0 | 1 | 2 | 0 | 0 | 0 |
| t_8_special_functions/t_8_10 | 3 | 0 (0.0%) | 0 | 0 | 0 | 0 | 0 | 0 | 3 |
| t_8_special_functions/t_8_2 | 11 | 6 (54.5%) | 0 | 0 | 0 | 5 | 0 | 0 | 0 |
| t_8_special_functions/t_8_3 | 10 | 7 (70.0%) | 2 | 0 | 0 | 2 | 1 | 0 | 0 |
| t_8_special_functions/t_8_4 | 7 | 2 (28.6%) | 2 | 0 | 0 | 2 | 3 | 0 | 0 |
| t_8_special_functions/t_8_5 | 7 | 2 (28.6%) | 0 | 0 | 0 | 5 | 0 | 0 | 0 |
| t_8_special_functions/t_8_6 | 11 | 7 (63.6%) | 5 | 0 | 0 | 2 | 2 | 0 | 0 |
| t_8_special_functions/t_8_7 | 1 | 1 (100.0%) | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| t_8_special_functions/t_8_8 | 10 | 5 (50.0%) | 2 | 2 | 0 | 1 | 2 | 0 | 0 |
| t_8_special_functions/t_8_9 | 20 | 0 (0.0%) | 0 | 0 | 0 | 0 | 0 | 0 | 20 |
| TOTAL | 3518 | 1311 (37.3%) | 573 | 195 | 2 | 321 | 1666 | 0 | 23 |
