# Scorecard 2026-11-24 (2): Rubi's NormalizeIntegrand/SimplifyIntegrand, errata for two rules

Sample: `--stride 20 --limit 3 --threads 4 --mem-gb 7`, backtracking. Previous (2026-11-24-utilities.md): 1311 correct (37.3%), 573 optimal, 2 wrong, 321 unevaluated, 1666 budget. The binary is the one before the shared rule constraints (commit 6a150a9 plus the NormalizeIntegrand port).

3518 cases of the Rubi test suite, 3 s of CPU each (1969s with 4 threads; 5 budget cases starved by the load ran again with a longer wall-clock limit).

| section | cases | correct | optimal | unverified | wrong | unevaluated | budget | error | parse |
|---|---|---|---|---|---|---|---|---|---|
| t_1_algebraic_functions/t_1_1_binomial_products | 700 | 365 (52.1%) | 168 | 92 | 0 | 5 | 238 | 0 | 0 |
| t_1_algebraic_functions/t_1_2_trinomial_products | 516 | 166 (32.2%) | 69 | 35 | 0 | 10 | 305 | 0 | 0 |
| t_1_algebraic_functions/t_1_3_miscellaneous | 69 | 29 (42.0%) | 13 | 6 | 0 | 7 | 27 | 0 | 0 |
| t_2_exponentials/t_2_1 | 5 | 4 (80.0%) | 2 | 0 | 0 | 0 | 1 | 0 | 0 |
| t_2_exponentials/t_2_2 | 5 | 3 (60.0%) | 0 | 0 | 0 | 2 | 0 | 0 | 0 |
| t_2_exponentials/t_2_3 | 39 | 32 (82.1%) | 23 | 1 | 0 | 4 | 2 | 0 | 0 |
| t_3_logarithms/t_3_1_2 | 9 | 9 (100.0%) | 8 | 0 | 0 | 0 | 0 | 0 | 0 |
| t_3_logarithms/t_3_1_4 | 23 | 9 (39.1%) | 7 | 2 | 0 | 2 | 10 | 0 | 0 |
| t_3_logarithms/t_3_1_5 | 12 | 9 (75.0%) | 3 | 0 | 0 | 0 | 3 | 0 | 0 |
| t_3_logarithms/t_3_2_1 | 16 | 6 (37.5%) | 4 | 0 | 0 | 4 | 6 | 0 | 0 |
| t_3_logarithms/t_3_2_2 | 13 | 6 (46.2%) | 6 | 0 | 0 | 0 | 7 | 0 | 0 |
| t_3_logarithms/t_3_2_3 | 6 | 2 (33.3%) | 1 | 0 | 0 | 0 | 4 | 0 | 0 |
| t_3_logarithms/t_3_3 | 27 | 9 (33.3%) | 3 | 0 | 0 | 4 | 14 | 0 | 0 |
| t_3_logarithms/t_3_4 | 32 | 14 (43.8%) | 10 | 0 | 0 | 4 | 14 | 0 | 0 |
| t_3_logarithms/t_3_5 | 16 | 11 (68.8%) | 9 | 0 | 0 | 1 | 4 | 0 | 0 |
| t_4_trig_functions/t_4_1_sine | 290 | 132 (45.5%) | 56 | 10 | 0 | 21 | 127 | 0 | 0 |
| t_4_trig_functions/t_4_2_cosine | 222 | 65 (29.3%) | 22 | 4 | 0 | 12 | 141 | 0 | 0 |
| t_4_trig_functions/t_4_3_tangent | 211 | 40 (19.0%) | 10 | 7 | 0 | 3 | 161 | 0 | 0 |
| t_4_trig_functions/t_4_4_cotangent | 18 | 8 (44.4%) | 3 | 0 | 0 | 1 | 9 | 0 | 0 |
| t_4_trig_functions/t_4_5_secant | 252 | 53 (21.0%) | 22 | 10 | 0 | 13 | 176 | 0 | 0 |
| t_4_trig_functions/t_4_6_cosecant | 15 | 10 (66.7%) | 5 | 1 | 0 | 2 | 2 | 0 | 0 |
| t_4_trig_functions/t_4_7_miscellaneous | 115 | 50 (43.5%) | 31 | 6 | 0 | 19 | 40 | 0 | 0 |
| t_5_inverse_trig_functions/t_5_1_inverse_sine | 70 | 18 (25.7%) | 11 | 4 | 0 | 14 | 34 | 0 | 0 |
| t_5_inverse_trig_functions/t_5_2_inverse_cosine | 19 | 10 (52.6%) | 3 | 0 | 0 | 4 | 5 | 0 | 0 |
| t_5_inverse_trig_functions/t_5_3_inverse_tangent | 106 | 31 (29.2%) | 9 | 1 | 0 | 27 | 47 | 0 | 0 |
| t_5_inverse_trig_functions/t_5_4_inverse_cotangent | 12 | 8 (66.7%) | 3 | 0 | 0 | 1 | 3 | 0 | 0 |
| t_5_inverse_trig_functions/t_5_5_inverse_secant | 11 | 4 (36.4%) | 1 | 1 | 0 | 1 | 5 | 0 | 0 |
| t_5_inverse_trig_functions/t_5_6_inverse_cosecant | 11 | 1 (9.1%) | 1 | 4 | 0 | 0 | 6 | 0 | 0 |
| t_6_hyperbolic_functions/t_6_1_hyperbolic_sine | 77 | 32 (41.6%) | 12 | 4 | 0 | 16 | 25 | 0 | 0 |
| t_6_hyperbolic_functions/t_6_2_hyperbolic_cosine | 41 | 22 (53.7%) | 8 | 2 | 0 | 10 | 7 | 0 | 0 |
| t_6_hyperbolic_functions/t_6_3_hyperbolic_tangent | 27 | 12 (44.4%) | 3 | 2 | 0 | 3 | 10 | 0 | 0 |
| t_6_hyperbolic_functions/t_6_4_hyperbolic_cotangent | 15 | 5 (33.3%) | 2 | 2 | 0 | 2 | 6 | 0 | 0 |
| t_6_hyperbolic_functions/t_6_5_hyperbolic_secant | 26 | 15 (57.7%) | 1 | 2 | 0 | 3 | 6 | 0 | 0 |
| t_6_hyperbolic_functions/t_6_6_hyperbolic_cosecant | 16 | 8 (50.0%) | 3 | 1 | 0 | 3 | 4 | 0 | 0 |
| t_6_hyperbolic_functions/t_6_7_miscellaneous | 52 | 29 (55.8%) | 16 | 1 | 0 | 16 | 6 | 0 | 0 |
| t_7_inverse_hyperbolic_functions/t_7_1_inverse_hyperbolic_sine | 57 | 17 (29.8%) | 7 | 2 | 0 | 13 | 25 | 0 | 0 |
| t_7_inverse_hyperbolic_functions/t_7_2_inverse_hyperbolic_cosine | 51 | 9 (17.6%) | 2 | 0 | 0 | 10 | 32 | 0 | 0 |
| t_7_inverse_hyperbolic_functions/t_7_3_inverse_hyperbolic_tangent | 131 | 44 (33.6%) | 18 | 7 | 0 | 15 | 65 | 0 | 0 |
| t_7_inverse_hyperbolic_functions/t_7_4_inverse_hyperbolic_cotangent | 62 | 19 (30.6%) | 6 | 1 | 0 | 13 | 29 | 0 | 0 |
| t_7_inverse_hyperbolic_functions/t_7_5_inverse_hyperbolic_secant | 15 | 7 (46.7%) | 4 | 0 | 0 | 1 | 7 | 0 | 0 |
| t_7_inverse_hyperbolic_functions/t_7_6_inverse_hyperbolic_cosecant | 12 | 5 (41.7%) | 2 | 0 | 0 | 1 | 6 | 0 | 0 |
| t_8_special_functions/t_8_1 | 16 | 14 (87.5%) | 3 | 0 | 0 | 2 | 0 | 0 | 0 |
| t_8_special_functions/t_8_10 | 3 | 0 (0.0%) | 0 | 0 | 0 | 0 | 0 | 0 | 3 |
| t_8_special_functions/t_8_2 | 11 | 6 (54.5%) | 0 | 0 | 0 | 5 | 0 | 0 | 0 |
| t_8_special_functions/t_8_3 | 10 | 7 (70.0%) | 2 | 0 | 0 | 2 | 1 | 0 | 0 |
| t_8_special_functions/t_8_4 | 7 | 2 (28.6%) | 2 | 0 | 0 | 2 | 3 | 0 | 0 |
| t_8_special_functions/t_8_5 | 7 | 2 (28.6%) | 0 | 0 | 0 | 5 | 0 | 0 | 0 |
| t_8_special_functions/t_8_6 | 11 | 7 (63.6%) | 5 | 0 | 0 | 3 | 1 | 0 | 0 |
| t_8_special_functions/t_8_7 | 1 | 1 (100.0%) | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| t_8_special_functions/t_8_8 | 10 | 5 (50.0%) | 2 | 2 | 0 | 1 | 2 | 0 | 0 |
| t_8_special_functions/t_8_9 | 20 | 0 (0.0%) | 0 | 0 | 0 | 0 | 0 | 0 | 20 |
| TOTAL | 3518 | 1372 (39.0%) | 601 | 210 | 0 | 287 | 1626 | 0 | 23 |
