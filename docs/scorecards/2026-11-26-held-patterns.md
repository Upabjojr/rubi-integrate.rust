# Scorecard 2026-11-26: held patterns evaluated

Sample: `--stride 20 --limit 3 --threads 4 --mem-gb 7`, backtracking, at fe5df85 (the generator evaluates held numbers and powers in patterns). Previous (2026-11-24-sum-index.md): 1750 correct (49.7%), 696 optimal, 0 wrong, 1154 budget.

3518 cases of the Rubi test suite, 3 s of CPU each (390s with 4 threads; 0 budget cases starved by the load ran again with a longer wall-clock limit).

| section | cases | correct | optimal | unverified | wrong | unevaluated | budget | error | parse |
|---|---|---|---|---|---|---|---|---|---|
| t_1_algebraic_functions/t_1_1_binomial_products | 700 | 519 (74.1%) | 220 | 39 | 0 | 3 | 139 | 0 | 0 |
| t_1_algebraic_functions/t_1_2_trinomial_products | 516 | 267 (51.7%) | 100 | 18 | 0 | 4 | 227 | 0 | 0 |
| t_1_algebraic_functions/t_1_3_miscellaneous | 69 | 51 (73.9%) | 21 | 1 | 0 | 3 | 14 | 0 | 0 |
| t_2_exponentials/t_2_1 | 5 | 4 (80.0%) | 2 | 0 | 0 | 0 | 1 | 0 | 0 |
| t_2_exponentials/t_2_2 | 5 | 3 (60.0%) | 0 | 0 | 0 | 2 | 0 | 0 | 0 |
| t_2_exponentials/t_2_3 | 39 | 35 (89.7%) | 27 | 0 | 0 | 4 | 0 | 0 | 0 |
| t_3_logarithms/t_3_1_2 | 9 | 9 (100.0%) | 8 | 0 | 0 | 0 | 0 | 0 | 0 |
| t_3_logarithms/t_3_1_4 | 23 | 16 (69.6%) | 9 | 1 | 0 | 2 | 4 | 0 | 0 |
| t_3_logarithms/t_3_1_5 | 12 | 9 (75.0%) | 3 | 0 | 0 | 0 | 3 | 0 | 0 |
| t_3_logarithms/t_3_2_1 | 16 | 7 (43.8%) | 5 | 0 | 0 | 4 | 5 | 0 | 0 |
| t_3_logarithms/t_3_2_2 | 13 | 7 (53.8%) | 7 | 0 | 0 | 0 | 6 | 0 | 0 |
| t_3_logarithms/t_3_2_3 | 6 | 4 (66.7%) | 2 | 0 | 0 | 0 | 2 | 0 | 0 |
| t_3_logarithms/t_3_3 | 27 | 13 (48.1%) | 5 | 0 | 0 | 4 | 10 | 0 | 0 |
| t_3_logarithms/t_3_4 | 32 | 15 (46.9%) | 10 | 0 | 0 | 5 | 12 | 0 | 0 |
| t_3_logarithms/t_3_5 | 16 | 12 (75.0%) | 10 | 0 | 0 | 1 | 3 | 0 | 0 |
| t_4_trig_functions/t_4_1_sine | 290 | 158 (54.5%) | 69 | 10 | 0 | 23 | 99 | 0 | 0 |
| t_4_trig_functions/t_4_2_cosine | 222 | 107 (48.2%) | 35 | 8 | 0 | 6 | 101 | 0 | 0 |
| t_4_trig_functions/t_4_3_tangent | 211 | 52 (24.6%) | 12 | 7 | 0 | 3 | 149 | 0 | 0 |
| t_4_trig_functions/t_4_4_cotangent | 18 | 10 (55.6%) | 3 | 0 | 0 | 1 | 7 | 0 | 0 |
| t_4_trig_functions/t_4_5_secant | 252 | 90 (35.7%) | 33 | 13 | 0 | 11 | 138 | 0 | 0 |
| t_4_trig_functions/t_4_6_cosecant | 15 | 10 (66.7%) | 5 | 1 | 0 | 2 | 2 | 0 | 0 |
| t_4_trig_functions/t_4_7_miscellaneous | 115 | 71 (61.7%) | 36 | 7 | 0 | 20 | 17 | 0 | 0 |
| t_5_inverse_trig_functions/t_5_1_inverse_sine | 70 | 33 (47.1%) | 21 | 4 | 0 | 13 | 20 | 0 | 0 |
| t_5_inverse_trig_functions/t_5_2_inverse_cosine | 19 | 12 (63.2%) | 4 | 0 | 0 | 4 | 3 | 0 | 0 |
| t_5_inverse_trig_functions/t_5_3_inverse_tangent | 106 | 44 (41.5%) | 12 | 4 | 0 | 28 | 30 | 0 | 0 |
| t_5_inverse_trig_functions/t_5_4_inverse_cotangent | 12 | 9 (75.0%) | 4 | 1 | 0 | 1 | 1 | 0 | 0 |
| t_5_inverse_trig_functions/t_5_5_inverse_secant | 11 | 5 (45.5%) | 1 | 0 | 0 | 1 | 5 | 0 | 0 |
| t_5_inverse_trig_functions/t_5_6_inverse_cosecant | 11 | 2 (18.2%) | 1 | 3 | 0 | 1 | 5 | 0 | 0 |
| t_6_hyperbolic_functions/t_6_1_hyperbolic_sine | 77 | 44 (57.1%) | 15 | 4 | 0 | 16 | 13 | 0 | 0 |
| t_6_hyperbolic_functions/t_6_2_hyperbolic_cosine | 41 | 25 (61.0%) | 10 | 2 | 0 | 10 | 4 | 0 | 0 |
| t_6_hyperbolic_functions/t_6_3_hyperbolic_tangent | 27 | 15 (55.6%) | 3 | 0 | 0 | 3 | 9 | 0 | 0 |
| t_6_hyperbolic_functions/t_6_4_hyperbolic_cotangent | 15 | 8 (53.3%) | 4 | 0 | 0 | 2 | 5 | 0 | 0 |
| t_6_hyperbolic_functions/t_6_5_hyperbolic_secant | 26 | 19 (73.1%) | 1 | 2 | 0 | 3 | 2 | 0 | 0 |
| t_6_hyperbolic_functions/t_6_6_hyperbolic_cosecant | 16 | 9 (56.2%) | 3 | 0 | 0 | 3 | 4 | 0 | 0 |
| t_6_hyperbolic_functions/t_6_7_miscellaneous | 52 | 32 (61.5%) | 17 | 0 | 0 | 16 | 4 | 0 | 0 |
| t_7_inverse_hyperbolic_functions/t_7_1_inverse_hyperbolic_sine | 57 | 26 (45.6%) | 11 | 1 | 0 | 11 | 19 | 0 | 0 |
| t_7_inverse_hyperbolic_functions/t_7_2_inverse_hyperbolic_cosine | 51 | 18 (35.3%) | 8 | 2 | 0 | 7 | 24 | 0 | 0 |
| t_7_inverse_hyperbolic_functions/t_7_3_inverse_hyperbolic_tangent | 131 | 77 (58.8%) | 30 | 3 | 0 | 9 | 42 | 0 | 0 |
| t_7_inverse_hyperbolic_functions/t_7_4_inverse_hyperbolic_cotangent | 62 | 40 (64.5%) | 18 | 2 | 0 | 2 | 18 | 0 | 0 |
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
| TOTAL | 3518 | 1947 (55.3%) | 805 | 135 | 0 | 251 | 1162 | 0 | 23 |
