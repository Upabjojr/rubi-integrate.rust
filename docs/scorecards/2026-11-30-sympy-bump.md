# Scorecard 2026-11-30 (2): sympy-extras-core 5599f8a, expand/together caches

Sample: `--stride 20 --limit 3 --threads 4 --mem-gb 7`, backtracking. Since 2026-11-30-simplify-cache.md (2914 correct, 82.8%): caches of expand, ExpandMma and together; sympy-extras-core 5599f8a (LambertW in the parser, heugcd within the time limit, 108 newer commits); the scorecard gives no `wrong` verdict from a hyper value (sympy-extras-core's numeric hyper is inaccurate near |z| = 1) and counts a result printed as Rubi's as correct. Many cases take 2.5-4.5 s and move between `correct` and `budget` from run to run (93 one way, 27 the other here).

3518 cases of the Rubi test suite, 3 s of CPU each (124s with 4 threads; 0 budget cases starved by the load ran again with a longer wall-clock limit).

| section | cases | correct | optimal | unverified | wrong | unevaluated | budget | error | parse |
|---|---|---|---|---|---|---|---|---|---|
| t_1_algebraic_functions/t_1_1_binomial_products | 700 | 636 (90.9%) | 334 | 4 | 0 | 3 | 57 | 0 | 0 |
| t_1_algebraic_functions/t_1_2_trinomial_products | 516 | 478 (92.6%) | 183 | 2 | 0 | 4 | 32 | 0 | 0 |
| t_1_algebraic_functions/t_1_3_miscellaneous | 69 | 65 (94.2%) | 37 | 1 | 0 | 2 | 1 | 0 | 0 |
| t_2_exponentials/t_2_1 | 5 | 5 (100.0%) | 2 | 0 | 0 | 0 | 0 | 0 | 0 |
| t_2_exponentials/t_2_2 | 5 | 5 (100.0%) | 3 | 0 | 0 | 0 | 0 | 0 | 0 |
| t_2_exponentials/t_2_3 | 39 | 38 (97.4%) | 29 | 0 | 0 | 1 | 0 | 0 | 0 |
| t_3_logarithms/t_3_1_2 | 9 | 9 (100.0%) | 9 | 0 | 0 | 0 | 0 | 0 | 0 |
| t_3_logarithms/t_3_1_4 | 23 | 22 (95.7%) | 15 | 0 | 0 | 0 | 1 | 0 | 0 |
| t_3_logarithms/t_3_1_5 | 12 | 12 (100.0%) | 6 | 0 | 0 | 0 | 0 | 0 | 0 |
| t_3_logarithms/t_3_2_1 | 16 | 16 (100.0%) | 10 | 0 | 0 | 0 | 0 | 0 | 0 |
| t_3_logarithms/t_3_2_2 | 13 | 13 (100.0%) | 11 | 0 | 0 | 0 | 0 | 0 | 0 |
| t_3_logarithms/t_3_2_3 | 6 | 6 (100.0%) | 5 | 0 | 0 | 0 | 0 | 0 | 0 |
| t_3_logarithms/t_3_3 | 27 | 24 (88.9%) | 15 | 0 | 0 | 1 | 2 | 0 | 0 |
| t_3_logarithms/t_3_4 | 32 | 29 (90.6%) | 17 | 0 | 0 | 1 | 2 | 0 | 0 |
| t_3_logarithms/t_3_5 | 16 | 15 (93.8%) | 9 | 0 | 0 | 0 | 1 | 0 | 0 |
| t_4_trig_functions/t_4_1_sine | 290 | 235 (81.0%) | 102 | 4 | 0 | 2 | 49 | 0 | 0 |
| t_4_trig_functions/t_4_2_cosine | 222 | 150 (67.6%) | 52 | 2 | 0 | 0 | 70 | 0 | 0 |
| t_4_trig_functions/t_4_3_tangent | 211 | 131 (62.1%) | 39 | 2 | 0 | 0 | 78 | 0 | 0 |
| t_4_trig_functions/t_4_4_cotangent | 18 | 16 (88.9%) | 5 | 0 | 0 | 0 | 2 | 0 | 0 |
| t_4_trig_functions/t_4_5_secant | 252 | 148 (58.7%) | 58 | 1 | 0 | 0 | 103 | 0 | 0 |
| t_4_trig_functions/t_4_6_cosecant | 15 | 14 (93.3%) | 6 | 0 | 0 | 0 | 1 | 0 | 0 |
| t_4_trig_functions/t_4_7_miscellaneous | 115 | 93 (80.9%) | 46 | 0 | 0 | 10 | 12 | 0 | 0 |
| t_5_inverse_trig_functions/t_5_1_inverse_sine | 70 | 56 (80.0%) | 37 | 2 | 0 | 3 | 9 | 0 | 0 |
| t_5_inverse_trig_functions/t_5_2_inverse_cosine | 19 | 19 (100.0%) | 9 | 0 | 0 | 0 | 0 | 0 | 0 |
| t_5_inverse_trig_functions/t_5_3_inverse_tangent | 106 | 85 (80.2%) | 41 | 4 | 0 | 1 | 16 | 0 | 0 |
| t_5_inverse_trig_functions/t_5_4_inverse_cotangent | 12 | 11 (91.7%) | 5 | 0 | 0 | 0 | 1 | 0 | 0 |
| t_5_inverse_trig_functions/t_5_5_inverse_secant | 11 | 6 (54.5%) | 4 | 0 | 0 | 1 | 4 | 0 | 0 |
| t_5_inverse_trig_functions/t_5_6_inverse_cosecant | 11 | 6 (54.5%) | 4 | 1 | 0 | 0 | 4 | 0 | 0 |
| t_6_hyperbolic_functions/t_6_1_hyperbolic_sine | 77 | 64 (83.1%) | 24 | 0 | 0 | 4 | 9 | 0 | 0 |
| t_6_hyperbolic_functions/t_6_2_hyperbolic_cosine | 41 | 36 (87.8%) | 17 | 0 | 0 | 2 | 3 | 0 | 0 |
| t_6_hyperbolic_functions/t_6_3_hyperbolic_tangent | 27 | 20 (74.1%) | 7 | 0 | 0 | 0 | 7 | 0 | 0 |
| t_6_hyperbolic_functions/t_6_4_hyperbolic_cotangent | 15 | 13 (86.7%) | 8 | 0 | 0 | 0 | 2 | 0 | 0 |
| t_6_hyperbolic_functions/t_6_5_hyperbolic_secant | 26 | 24 (92.3%) | 6 | 0 | 0 | 0 | 2 | 0 | 0 |
| t_6_hyperbolic_functions/t_6_6_hyperbolic_cosecant | 16 | 15 (93.8%) | 6 | 0 | 0 | 0 | 1 | 0 | 0 |
| t_6_hyperbolic_functions/t_6_7_miscellaneous | 52 | 48 (92.3%) | 24 | 0 | 0 | 3 | 1 | 0 | 0 |
| t_7_inverse_hyperbolic_functions/t_7_1_inverse_hyperbolic_sine | 57 | 50 (87.7%) | 28 | 0 | 0 | 1 | 6 | 0 | 0 |
| t_7_inverse_hyperbolic_functions/t_7_2_inverse_hyperbolic_cosine | 51 | 40 (78.4%) | 21 | 0 | 0 | 3 | 8 | 0 | 0 |
| t_7_inverse_hyperbolic_functions/t_7_3_inverse_hyperbolic_tangent | 131 | 117 (89.3%) | 59 | 0 | 0 | 1 | 13 | 0 | 0 |
| t_7_inverse_hyperbolic_functions/t_7_4_inverse_hyperbolic_cotangent | 62 | 56 (90.3%) | 30 | 0 | 0 | 0 | 6 | 0 | 0 |
| t_7_inverse_hyperbolic_functions/t_7_5_inverse_hyperbolic_secant | 15 | 9 (60.0%) | 3 | 0 | 0 | 2 | 4 | 0 | 0 |
| t_7_inverse_hyperbolic_functions/t_7_6_inverse_hyperbolic_cosecant | 12 | 8 (66.7%) | 3 | 0 | 0 | 1 | 3 | 0 | 0 |
| t_8_special_functions/t_8_1 | 16 | 16 (100.0%) | 4 | 0 | 0 | 0 | 0 | 0 | 0 |
| t_8_special_functions/t_8_10 | 3 | 0 (0.0%) | 0 | 0 | 0 | 0 | 0 | 0 | 3 |
| t_8_special_functions/t_8_2 | 11 | 11 (100.0%) | 2 | 0 | 0 | 0 | 0 | 0 | 0 |
| t_8_special_functions/t_8_3 | 10 | 9 (90.0%) | 4 | 0 | 0 | 1 | 0 | 0 | 0 |
| t_8_special_functions/t_8_4 | 7 | 7 (100.0%) | 2 | 0 | 0 | 0 | 0 | 0 | 0 |
| t_8_special_functions/t_8_5 | 7 | 6 (85.7%) | 2 | 0 | 0 | 0 | 1 | 0 | 0 |
| t_8_special_functions/t_8_6 | 11 | 11 (100.0%) | 7 | 0 | 0 | 0 | 0 | 0 | 0 |
| t_8_special_functions/t_8_7 | 1 | 1 (100.0%) | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| t_8_special_functions/t_8_8 | 10 | 10 (100.0%) | 4 | 0 | 0 | 0 | 0 | 0 | 0 |
| t_8_special_functions/t_8_9 | 20 | 20 (100.0%) | 17 | 0 | 0 | 0 | 0 | 0 | 0 |
| TOTAL | 3518 | 2934 (83.4%) | 1371 | 23 | 0 | 47 | 511 | 0 | 3 |
