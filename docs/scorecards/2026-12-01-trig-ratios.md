# Scorecard 2026-12-01 (2): trig ratios, hidden constants, ArcTan[x, y], Log[b, z]

Sample: `--stride 20 --limit 3 --threads 4 --mem-gb 7`, backtracking. Since 2026-12-01-faster-checks.md (3119 correct, 88.7%, a run at night): the matcher's subject writes trig ratios as Mathematica's Times, irrational constants and non-polynomial coefficients in x are parameter symbols in the polynomial utilities (in hash maps), ArcTan[x, y] is atan2(y, x), Log[b, z] the logarithm to the base b. This run was on a busier machine (load average 4-7 from other jobs): of the cases correct in the night run, 148 ran out of time here, and timed alone with each new feature switched off (RUBI_NO_TRIG_RATIOS, RUBI_NO_HIDE, RUBI_NO_HIDE_FOR) a sample of them takes the same 3-4 s; the 704 cases of --stride 100 gave 630 (89.5%) on this code. Many cases take 2.5-4.5 s, and the score moves by some points with the load.

3518 cases of the Rubi test suite, 3 s of CPU each (148s with 4 threads; 1 budget cases starved by the load ran again with a longer wall-clock limit).

| section | cases | correct | optimal | unverified | wrong | unevaluated | budget | error | parse |
|---|---|---|---|---|---|---|---|---|---|
| t_1_algebraic_functions/t_1_1_binomial_products | 700 | 630 (90.0%) | 344 | 1 | 0 | 1 | 68 | 0 | 0 |
| t_1_algebraic_functions/t_1_2_trinomial_products | 516 | 491 (95.2%) | 193 | 0 | 0 | 2 | 23 | 0 | 0 |
| t_1_algebraic_functions/t_1_3_miscellaneous | 69 | 66 (95.7%) | 38 | 0 | 0 | 2 | 1 | 0 | 0 |
| t_2_exponentials/t_2_1 | 5 | 5 (100.0%) | 2 | 0 | 0 | 0 | 0 | 0 | 0 |
| t_2_exponentials/t_2_2 | 5 | 5 (100.0%) | 3 | 0 | 0 | 0 | 0 | 0 | 0 |
| t_2_exponentials/t_2_3 | 39 | 38 (97.4%) | 29 | 0 | 0 | 1 | 0 | 0 | 0 |
| t_3_logarithms/t_3_1_2 | 9 | 9 (100.0%) | 9 | 0 | 0 | 0 | 0 | 0 | 0 |
| t_3_logarithms/t_3_1_4 | 23 | 22 (95.7%) | 15 | 0 | 0 | 0 | 1 | 0 | 0 |
| t_3_logarithms/t_3_1_5 | 12 | 12 (100.0%) | 6 | 0 | 0 | 0 | 0 | 0 | 0 |
| t_3_logarithms/t_3_2_1 | 16 | 16 (100.0%) | 10 | 0 | 0 | 0 | 0 | 0 | 0 |
| t_3_logarithms/t_3_2_2 | 13 | 13 (100.0%) | 11 | 0 | 0 | 0 | 0 | 0 | 0 |
| t_3_logarithms/t_3_2_3 | 6 | 6 (100.0%) | 5 | 0 | 0 | 0 | 0 | 0 | 0 |
| t_3_logarithms/t_3_3 | 27 | 26 (96.3%) | 17 | 0 | 0 | 1 | 0 | 0 | 0 |
| t_3_logarithms/t_3_4 | 32 | 30 (93.8%) | 17 | 0 | 0 | 1 | 1 | 0 | 0 |
| t_3_logarithms/t_3_5 | 16 | 15 (93.8%) | 9 | 0 | 0 | 0 | 1 | 0 | 0 |
| t_4_trig_functions/t_4_1_sine | 290 | 259 (89.3%) | 119 | 2 | 0 | 1 | 28 | 0 | 0 |
| t_4_trig_functions/t_4_2_cosine | 222 | 152 (68.5%) | 55 | 1 | 0 | 0 | 69 | 0 | 0 |
| t_4_trig_functions/t_4_3_tangent | 211 | 115 (54.5%) | 38 | 2 | 0 | 0 | 94 | 0 | 0 |
| t_4_trig_functions/t_4_4_cotangent | 18 | 15 (83.3%) | 4 | 0 | 0 | 0 | 3 | 0 | 0 |
| t_4_trig_functions/t_4_5_secant | 252 | 146 (57.9%) | 57 | 1 | 0 | 1 | 104 | 0 | 0 |
| t_4_trig_functions/t_4_6_cosecant | 15 | 14 (93.3%) | 7 | 0 | 0 | 0 | 1 | 0 | 0 |
| t_4_trig_functions/t_4_7_miscellaneous | 115 | 103 (89.6%) | 48 | 0 | 0 | 6 | 6 | 0 | 0 |
| t_5_inverse_trig_functions/t_5_1_inverse_sine | 70 | 58 (82.9%) | 39 | 2 | 0 | 3 | 7 | 0 | 0 |
| t_5_inverse_trig_functions/t_5_2_inverse_cosine | 19 | 19 (100.0%) | 10 | 0 | 0 | 0 | 0 | 0 | 0 |
| t_5_inverse_trig_functions/t_5_3_inverse_tangent | 106 | 89 (84.0%) | 44 | 5 | 0 | 1 | 11 | 0 | 0 |
| t_5_inverse_trig_functions/t_5_4_inverse_cotangent | 12 | 12 (100.0%) | 6 | 0 | 0 | 0 | 0 | 0 | 0 |
| t_5_inverse_trig_functions/t_5_5_inverse_secant | 11 | 9 (81.8%) | 4 | 0 | 0 | 0 | 2 | 0 | 0 |
| t_5_inverse_trig_functions/t_5_6_inverse_cosecant | 11 | 8 (72.7%) | 5 | 1 | 0 | 0 | 2 | 0 | 0 |
| t_6_hyperbolic_functions/t_6_1_hyperbolic_sine | 77 | 67 (87.0%) | 25 | 1 | 0 | 2 | 7 | 0 | 0 |
| t_6_hyperbolic_functions/t_6_2_hyperbolic_cosine | 41 | 38 (92.7%) | 17 | 0 | 0 | 1 | 2 | 0 | 0 |
| t_6_hyperbolic_functions/t_6_3_hyperbolic_tangent | 27 | 22 (81.5%) | 7 | 0 | 0 | 0 | 5 | 0 | 0 |
| t_6_hyperbolic_functions/t_6_4_hyperbolic_cotangent | 15 | 13 (86.7%) | 8 | 0 | 0 | 0 | 2 | 0 | 0 |
| t_6_hyperbolic_functions/t_6_5_hyperbolic_secant | 26 | 25 (96.2%) | 6 | 0 | 0 | 0 | 1 | 0 | 0 |
| t_6_hyperbolic_functions/t_6_6_hyperbolic_cosecant | 16 | 15 (93.8%) | 6 | 0 | 0 | 0 | 1 | 0 | 0 |
| t_6_hyperbolic_functions/t_6_7_miscellaneous | 52 | 51 (98.1%) | 25 | 0 | 0 | 0 | 1 | 0 | 0 |
| t_7_inverse_hyperbolic_functions/t_7_1_inverse_hyperbolic_sine | 57 | 51 (89.5%) | 29 | 0 | 0 | 0 | 6 | 0 | 0 |
| t_7_inverse_hyperbolic_functions/t_7_2_inverse_hyperbolic_cosine | 51 | 41 (80.4%) | 23 | 0 | 0 | 4 | 6 | 0 | 0 |
| t_7_inverse_hyperbolic_functions/t_7_3_inverse_hyperbolic_tangent | 131 | 119 (90.8%) | 64 | 0 | 0 | 1 | 11 | 0 | 0 |
| t_7_inverse_hyperbolic_functions/t_7_4_inverse_hyperbolic_cotangent | 62 | 59 (95.2%) | 31 | 0 | 0 | 0 | 3 | 0 | 0 |
| t_7_inverse_hyperbolic_functions/t_7_5_inverse_hyperbolic_secant | 15 | 11 (73.3%) | 7 | 0 | 0 | 0 | 4 | 0 | 0 |
| t_7_inverse_hyperbolic_functions/t_7_6_inverse_hyperbolic_cosecant | 12 | 9 (75.0%) | 3 | 0 | 0 | 0 | 3 | 0 | 0 |
| t_8_special_functions/t_8_1 | 16 | 16 (100.0%) | 5 | 0 | 0 | 0 | 0 | 0 | 0 |
| t_8_special_functions/t_8_10 | 3 | 0 (0.0%) | 0 | 0 | 0 | 0 | 0 | 0 | 3 |
| t_8_special_functions/t_8_2 | 11 | 11 (100.0%) | 3 | 0 | 0 | 0 | 0 | 0 | 0 |
| t_8_special_functions/t_8_3 | 10 | 9 (90.0%) | 5 | 0 | 0 | 0 | 1 | 0 | 0 |
| t_8_special_functions/t_8_4 | 7 | 7 (100.0%) | 2 | 0 | 0 | 0 | 0 | 0 | 0 |
| t_8_special_functions/t_8_5 | 7 | 6 (85.7%) | 2 | 0 | 0 | 0 | 1 | 0 | 0 |
| t_8_special_functions/t_8_6 | 11 | 11 (100.0%) | 7 | 0 | 0 | 0 | 0 | 0 | 0 |
| t_8_special_functions/t_8_7 | 1 | 1 (100.0%) | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| t_8_special_functions/t_8_8 | 10 | 10 (100.0%) | 4 | 0 | 0 | 0 | 0 | 0 | 0 |
| t_8_special_functions/t_8_9 | 20 | 20 (100.0%) | 17 | 0 | 0 | 0 | 0 | 0 | 0 |
| TOTAL | 3518 | 2995 (85.1%) | 1440 | 16 | 0 | 28 | 476 | 0 | 3 |
