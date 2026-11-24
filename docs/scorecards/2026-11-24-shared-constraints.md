# Scorecard 2026-11-24 (3): equal rule constraints shared

Sample: `--stride 20 --limit 3 --threads 4 --mem-gb 7`, backtracking. Previous (2026-11-24-normalize.md): 1372 correct (39.0%), 601 optimal, 0 wrong, 287 unevaluated, 1626 budget. The many-to-one matcher now shares the states of equal conditions (commit a9a44be), so integrations run 32-38% faster and about 450 budget cases finish. The 2 wrong results leak the index of a `Sum` (fixed in the next commit).

3518 cases of the Rubi test suite, 3 s of CPU each (477s with 4 threads; 38 budget cases starved by the load ran again with a longer wall-clock limit).

| section | cases | correct | optimal | unverified | wrong | unevaluated | budget | error | parse |
|---|---|---|---|---|---|---|---|---|---|
| t_1_algebraic_functions/t_1_1_binomial_products | 700 | 452 (64.6%) | 192 | 111 | 1 | 4 | 132 | 0 | 0 |
| t_1_algebraic_functions/t_1_2_trinomial_products | 516 | 260 (50.4%) | 90 | 56 | 0 | 8 | 192 | 0 | 0 |
| t_1_algebraic_functions/t_1_3_miscellaneous | 69 | 39 (56.5%) | 15 | 7 | 0 | 9 | 14 | 0 | 0 |
| t_2_exponentials/t_2_1 | 5 | 4 (80.0%) | 2 | 0 | 0 | 0 | 1 | 0 | 0 |
| t_2_exponentials/t_2_2 | 5 | 3 (60.0%) | 0 | 0 | 0 | 2 | 0 | 0 | 0 |
| t_2_exponentials/t_2_3 | 39 | 33 (84.6%) | 24 | 1 | 0 | 4 | 1 | 0 | 0 |
| t_3_logarithms/t_3_1_2 | 9 | 9 (100.0%) | 8 | 0 | 0 | 0 | 0 | 0 | 0 |
| t_3_logarithms/t_3_1_4 | 23 | 15 (65.2%) | 8 | 2 | 0 | 2 | 4 | 0 | 0 |
| t_3_logarithms/t_3_1_5 | 12 | 9 (75.0%) | 3 | 0 | 0 | 0 | 3 | 0 | 0 |
| t_3_logarithms/t_3_2_1 | 16 | 8 (50.0%) | 4 | 0 | 0 | 4 | 4 | 0 | 0 |
| t_3_logarithms/t_3_2_2 | 13 | 10 (76.9%) | 8 | 0 | 0 | 0 | 3 | 0 | 0 |
| t_3_logarithms/t_3_2_3 | 6 | 4 (66.7%) | 1 | 0 | 0 | 0 | 2 | 0 | 0 |
| t_3_logarithms/t_3_3 | 27 | 12 (44.4%) | 4 | 0 | 0 | 4 | 11 | 0 | 0 |
| t_3_logarithms/t_3_4 | 32 | 16 (50.0%) | 10 | 0 | 0 | 6 | 10 | 0 | 0 |
| t_3_logarithms/t_3_5 | 16 | 12 (75.0%) | 10 | 0 | 0 | 1 | 3 | 0 | 0 |
| t_4_trig_functions/t_4_1_sine | 290 | 157 (54.1%) | 60 | 15 | 0 | 26 | 92 | 0 | 0 |
| t_4_trig_functions/t_4_2_cosine | 222 | 73 (32.9%) | 22 | 4 | 0 | 14 | 131 | 0 | 0 |
| t_4_trig_functions/t_4_3_tangent | 211 | 62 (29.4%) | 16 | 12 | 0 | 4 | 133 | 0 | 0 |
| t_4_trig_functions/t_4_4_cotangent | 18 | 10 (55.6%) | 3 | 0 | 0 | 1 | 7 | 0 | 0 |
| t_4_trig_functions/t_4_5_secant | 252 | 72 (28.6%) | 26 | 13 | 0 | 16 | 151 | 0 | 0 |
| t_4_trig_functions/t_4_6_cosecant | 15 | 11 (73.3%) | 5 | 1 | 0 | 2 | 1 | 0 | 0 |
| t_4_trig_functions/t_4_7_miscellaneous | 115 | 63 (54.8%) | 35 | 9 | 0 | 22 | 21 | 0 | 0 |
| t_5_inverse_trig_functions/t_5_1_inverse_sine | 70 | 27 (38.6%) | 17 | 4 | 0 | 15 | 24 | 0 | 0 |
| t_5_inverse_trig_functions/t_5_2_inverse_cosine | 19 | 11 (57.9%) | 3 | 0 | 0 | 4 | 4 | 0 | 0 |
| t_5_inverse_trig_functions/t_5_3_inverse_tangent | 106 | 37 (34.9%) | 10 | 5 | 0 | 30 | 34 | 0 | 0 |
| t_5_inverse_trig_functions/t_5_4_inverse_cotangent | 12 | 8 (66.7%) | 3 | 1 | 0 | 1 | 2 | 0 | 0 |
| t_5_inverse_trig_functions/t_5_5_inverse_secant | 11 | 4 (36.4%) | 1 | 1 | 0 | 1 | 5 | 0 | 0 |
| t_5_inverse_trig_functions/t_5_6_inverse_cosecant | 11 | 1 (9.1%) | 1 | 4 | 0 | 1 | 5 | 0 | 0 |
| t_6_hyperbolic_functions/t_6_1_hyperbolic_sine | 77 | 35 (45.5%) | 13 | 5 | 0 | 16 | 21 | 0 | 0 |
| t_6_hyperbolic_functions/t_6_2_hyperbolic_cosine | 41 | 22 (53.7%) | 8 | 2 | 0 | 11 | 6 | 0 | 0 |
| t_6_hyperbolic_functions/t_6_3_hyperbolic_tangent | 27 | 12 (44.4%) | 3 | 3 | 0 | 3 | 9 | 0 | 0 |
| t_6_hyperbolic_functions/t_6_4_hyperbolic_cotangent | 15 | 6 (40.0%) | 2 | 2 | 0 | 2 | 5 | 0 | 0 |
| t_6_hyperbolic_functions/t_6_5_hyperbolic_secant | 26 | 18 (69.2%) | 1 | 2 | 0 | 3 | 3 | 0 | 0 |
| t_6_hyperbolic_functions/t_6_6_hyperbolic_cosecant | 16 | 8 (50.0%) | 3 | 1 | 0 | 3 | 4 | 0 | 0 |
| t_6_hyperbolic_functions/t_6_7_miscellaneous | 52 | 31 (59.6%) | 16 | 1 | 1 | 16 | 3 | 0 | 0 |
| t_7_inverse_hyperbolic_functions/t_7_1_inverse_hyperbolic_sine | 57 | 19 (33.3%) | 8 | 2 | 0 | 13 | 23 | 0 | 0 |
| t_7_inverse_hyperbolic_functions/t_7_2_inverse_hyperbolic_cosine | 51 | 10 (19.6%) | 3 | 1 | 0 | 11 | 29 | 0 | 0 |
| t_7_inverse_hyperbolic_functions/t_7_3_inverse_hyperbolic_tangent | 131 | 64 (48.9%) | 25 | 10 | 0 | 16 | 41 | 0 | 0 |
| t_7_inverse_hyperbolic_functions/t_7_4_inverse_hyperbolic_cotangent | 62 | 21 (33.9%) | 6 | 1 | 0 | 13 | 27 | 0 | 0 |
| t_7_inverse_hyperbolic_functions/t_7_5_inverse_hyperbolic_secant | 15 | 8 (53.3%) | 5 | 0 | 0 | 1 | 6 | 0 | 0 |
| t_7_inverse_hyperbolic_functions/t_7_6_inverse_hyperbolic_cosecant | 12 | 6 (50.0%) | 2 | 0 | 0 | 2 | 4 | 0 | 0 |
| t_8_special_functions/t_8_1 | 16 | 14 (87.5%) | 3 | 0 | 0 | 2 | 0 | 0 | 0 |
| t_8_special_functions/t_8_10 | 3 | 0 (0.0%) | 0 | 0 | 0 | 0 | 0 | 0 | 3 |
| t_8_special_functions/t_8_2 | 11 | 6 (54.5%) | 0 | 0 | 0 | 5 | 0 | 0 | 0 |
| t_8_special_functions/t_8_3 | 10 | 7 (70.0%) | 2 | 0 | 0 | 2 | 1 | 0 | 0 |
| t_8_special_functions/t_8_4 | 7 | 2 (28.6%) | 2 | 0 | 0 | 2 | 3 | 0 | 0 |
| t_8_special_functions/t_8_5 | 7 | 2 (28.6%) | 0 | 0 | 0 | 5 | 0 | 0 | 0 |
| t_8_special_functions/t_8_6 | 11 | 8 (72.7%) | 5 | 0 | 0 | 3 | 0 | 0 | 0 |
| t_8_special_functions/t_8_7 | 1 | 1 (100.0%) | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| t_8_special_functions/t_8_8 | 10 | 5 (50.0%) | 2 | 2 | 0 | 1 | 2 | 0 | 0 |
| t_8_special_functions/t_8_9 | 20 | 0 (0.0%) | 0 | 0 | 0 | 0 | 0 | 0 | 20 |
| TOTAL | 3518 | 1727 (49.1%) | 690 | 278 | 2 | 311 | 1177 | 0 | 23 |
