# Scorecard 2026-11-26 (2): FixInertTrigFunction and UnifyInertTrigFunction

Sample: `--stride 20 --limit 3 --threads 4 --mem-gb 7`, backtracking, at 7b01436. Previous (2026-11-26-held-patterns.md): 1947 correct (55.3%), 805 optimal, 0 wrong, 1162 budget. 136 cases became correct; 80 correct ones became budget cases, all algebraic integrands the trig change does not touch: a build ran on the machine during this run, so the gain is understated.

3518 cases of the Rubi test suite, 3 s of CPU each (2178s with 4 threads; 343 budget cases starved by the load ran again with a longer wall-clock limit).

| section | cases | correct | optimal | unverified | wrong | unevaluated | budget | error | parse |
|---|---|---|---|---|---|---|---|---|---|
| t_1_algebraic_functions/t_1_1_binomial_products | 700 | 515 (73.6%) | 216 | 38 | 0 | 3 | 144 | 0 | 0 |
| t_1_algebraic_functions/t_1_2_trinomial_products | 516 | 306 (59.3%) | 111 | 19 | 0 | 4 | 187 | 0 | 0 |
| t_1_algebraic_functions/t_1_3_miscellaneous | 69 | 55 (79.7%) | 21 | 1 | 0 | 3 | 10 | 0 | 0 |
| t_2_exponentials/t_2_1 | 5 | 4 (80.0%) | 2 | 0 | 0 | 0 | 1 | 0 | 0 |
| t_2_exponentials/t_2_2 | 5 | 3 (60.0%) | 0 | 0 | 0 | 2 | 0 | 0 | 0 |
| t_2_exponentials/t_2_3 | 39 | 35 (89.7%) | 27 | 0 | 0 | 4 | 0 | 0 | 0 |
| t_3_logarithms/t_3_1_2 | 9 | 9 (100.0%) | 8 | 0 | 0 | 0 | 0 | 0 | 0 |
| t_3_logarithms/t_3_1_4 | 23 | 15 (65.2%) | 9 | 1 | 0 | 2 | 5 | 0 | 0 |
| t_3_logarithms/t_3_1_5 | 12 | 9 (75.0%) | 3 | 0 | 0 | 0 | 3 | 0 | 0 |
| t_3_logarithms/t_3_2_1 | 16 | 7 (43.8%) | 5 | 0 | 0 | 4 | 5 | 0 | 0 |
| t_3_logarithms/t_3_2_2 | 13 | 11 (84.6%) | 9 | 0 | 0 | 0 | 2 | 0 | 0 |
| t_3_logarithms/t_3_2_3 | 6 | 5 (83.3%) | 2 | 0 | 0 | 0 | 1 | 0 | 0 |
| t_3_logarithms/t_3_3 | 27 | 13 (48.1%) | 5 | 0 | 0 | 4 | 10 | 0 | 0 |
| t_3_logarithms/t_3_4 | 32 | 15 (46.9%) | 10 | 0 | 0 | 4 | 13 | 0 | 0 |
| t_3_logarithms/t_3_5 | 16 | 12 (75.0%) | 10 | 0 | 0 | 1 | 3 | 0 | 0 |
| t_4_trig_functions/t_4_1_sine | 290 | 174 (60.0%) | 66 | 11 | 0 | 13 | 92 | 0 | 0 |
| t_4_trig_functions/t_4_2_cosine | 222 | 104 (46.8%) | 37 | 5 | 0 | 6 | 107 | 0 | 0 |
| t_4_trig_functions/t_4_3_tangent | 211 | 68 (32.2%) | 16 | 7 | 0 | 2 | 134 | 0 | 0 |
| t_4_trig_functions/t_4_4_cotangent | 18 | 10 (55.6%) | 3 | 0 | 0 | 1 | 7 | 0 | 0 |
| t_4_trig_functions/t_4_5_secant | 252 | 83 (32.9%) | 26 | 13 | 0 | 7 | 149 | 0 | 0 |
| t_4_trig_functions/t_4_6_cosecant | 15 | 11 (73.3%) | 6 | 1 | 0 | 1 | 2 | 0 | 0 |
| t_4_trig_functions/t_4_7_miscellaneous | 115 | 70 (60.9%) | 35 | 7 | 0 | 15 | 23 | 0 | 0 |
| t_5_inverse_trig_functions/t_5_1_inverse_sine | 70 | 30 (42.9%) | 19 | 4 | 0 | 13 | 23 | 0 | 0 |
| t_5_inverse_trig_functions/t_5_2_inverse_cosine | 19 | 11 (57.9%) | 4 | 0 | 0 | 4 | 4 | 0 | 0 |
| t_5_inverse_trig_functions/t_5_3_inverse_tangent | 106 | 42 (39.6%) | 12 | 3 | 0 | 27 | 34 | 0 | 0 |
| t_5_inverse_trig_functions/t_5_4_inverse_cotangent | 12 | 9 (75.0%) | 4 | 0 | 0 | 1 | 2 | 0 | 0 |
| t_5_inverse_trig_functions/t_5_5_inverse_secant | 11 | 5 (45.5%) | 1 | 0 | 0 | 1 | 5 | 0 | 0 |
| t_5_inverse_trig_functions/t_5_6_inverse_cosecant | 11 | 2 (18.2%) | 1 | 3 | 0 | 0 | 6 | 0 | 0 |
| t_6_hyperbolic_functions/t_6_1_hyperbolic_sine | 77 | 45 (58.4%) | 15 | 4 | 0 | 13 | 15 | 0 | 0 |
| t_6_hyperbolic_functions/t_6_2_hyperbolic_cosine | 41 | 26 (63.4%) | 10 | 2 | 0 | 10 | 3 | 0 | 0 |
| t_6_hyperbolic_functions/t_6_3_hyperbolic_tangent | 27 | 16 (59.3%) | 3 | 0 | 0 | 1 | 10 | 0 | 0 |
| t_6_hyperbolic_functions/t_6_4_hyperbolic_cotangent | 15 | 9 (60.0%) | 5 | 0 | 0 | 1 | 5 | 0 | 0 |
| t_6_hyperbolic_functions/t_6_5_hyperbolic_secant | 26 | 18 (69.2%) | 1 | 1 | 0 | 2 | 5 | 0 | 0 |
| t_6_hyperbolic_functions/t_6_6_hyperbolic_cosecant | 16 | 11 (68.8%) | 3 | 0 | 0 | 2 | 3 | 0 | 0 |
| t_6_hyperbolic_functions/t_6_7_miscellaneous | 52 | 35 (67.3%) | 18 | 0 | 0 | 12 | 5 | 0 | 0 |
| t_7_inverse_hyperbolic_functions/t_7_1_inverse_hyperbolic_sine | 57 | 23 (40.4%) | 9 | 1 | 0 | 11 | 22 | 0 | 0 |
| t_7_inverse_hyperbolic_functions/t_7_2_inverse_hyperbolic_cosine | 51 | 17 (33.3%) | 8 | 2 | 0 | 7 | 25 | 0 | 0 |
| t_7_inverse_hyperbolic_functions/t_7_3_inverse_hyperbolic_tangent | 131 | 74 (56.5%) | 30 | 3 | 0 | 9 | 45 | 0 | 0 |
| t_7_inverse_hyperbolic_functions/t_7_4_inverse_hyperbolic_cotangent | 62 | 36 (58.1%) | 17 | 1 | 0 | 2 | 23 | 0 | 0 |
| t_7_inverse_hyperbolic_functions/t_7_5_inverse_hyperbolic_secant | 15 | 8 (53.3%) | 4 | 0 | 0 | 1 | 6 | 0 | 0 |
| t_7_inverse_hyperbolic_functions/t_7_6_inverse_hyperbolic_cosecant | 12 | 6 (50.0%) | 2 | 0 | 0 | 2 | 4 | 0 | 0 |
| t_8_special_functions/t_8_1 | 16 | 14 (87.5%) | 3 | 0 | 0 | 2 | 0 | 0 | 0 |
| t_8_special_functions/t_8_10 | 3 | 0 (0.0%) | 0 | 0 | 0 | 0 | 0 | 0 | 3 |
| t_8_special_functions/t_8_2 | 11 | 6 (54.5%) | 0 | 0 | 0 | 5 | 0 | 0 | 0 |
| t_8_special_functions/t_8_3 | 10 | 7 (70.0%) | 2 | 0 | 0 | 2 | 1 | 0 | 0 |
| t_8_special_functions/t_8_4 | 7 | 2 (28.6%) | 2 | 0 | 0 | 2 | 3 | 0 | 0 |
| t_8_special_functions/t_8_5 | 7 | 2 (28.6%) | 0 | 0 | 0 | 5 | 0 | 0 | 0 |
| t_8_special_functions/t_8_6 | 11 | 8 (72.7%) | 5 | 0 | 0 | 3 | 0 | 0 | 0 |
| t_8_special_functions/t_8_7 | 1 | 1 (100.0%) | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| t_8_special_functions/t_8_8 | 10 | 6 (60.0%) | 2 | 2 | 0 | 1 | 1 | 0 | 0 |
| t_8_special_functions/t_8_9 | 20 | 0 (0.0%) | 0 | 0 | 0 | 0 | 0 | 0 | 20 |
| TOTAL | 3518 | 2003 (56.9%) | 807 | 129 | 0 | 215 | 1148 | 0 | 23 |
