# Scorecard 2026-11-30: Gaussian coefficients, simplify cache, scoring of give-ups

Sample: `--stride 20 --limit 3 --threads 4 --mem-gb 7`, backtracking, Rt as Rubi's RtAux. Changes since 2026-11-27-defaults.md (2664 correct, 75.7%): I as a parameter symbol in the polynomial utilities (sympy-extras-core has no ZZ_I), sympy-extras-core's simplify cached per thread, and the scoring: a result with Unintegrable/CannotIntegrate is correct when Rubi's has them too and the two agree; a result with no reliable numeric value is correct when it is Rubi's up to a constant or its derivative simplifies to the integrand.

3518 cases of the Rubi test suite, 3 s of CPU each (58s with 4 threads; 0 budget cases starved by the load ran again with a longer wall-clock limit).

| section | cases | correct | optimal | unverified | wrong | unevaluated | budget | error | parse |
|---|---|---|---|---|---|---|---|---|---|
| t_1_algebraic_functions/t_1_1_binomial_products | 700 | 636 (90.9%) | 339 | 16 | 0 | 3 | 45 | 0 | 0 |
| t_1_algebraic_functions/t_1_2_trinomial_products | 516 | 476 (92.2%) | 187 | 12 | 0 | 3 | 25 | 0 | 0 |
| t_1_algebraic_functions/t_1_3_miscellaneous | 69 | 64 (92.8%) | 37 | 1 | 0 | 2 | 2 | 0 | 0 |
| t_2_exponentials/t_2_1 | 5 | 5 (100.0%) | 2 | 0 | 0 | 0 | 0 | 0 | 0 |
| t_2_exponentials/t_2_2 | 5 | 5 (100.0%) | 3 | 0 | 0 | 0 | 0 | 0 | 0 |
| t_2_exponentials/t_2_3 | 39 | 38 (97.4%) | 29 | 0 | 0 | 1 | 0 | 0 | 0 |
| t_3_logarithms/t_3_1_2 | 9 | 9 (100.0%) | 9 | 0 | 0 | 0 | 0 | 0 | 0 |
| t_3_logarithms/t_3_1_4 | 23 | 21 (91.3%) | 15 | 1 | 0 | 0 | 1 | 0 | 0 |
| t_3_logarithms/t_3_1_5 | 12 | 12 (100.0%) | 6 | 0 | 0 | 0 | 0 | 0 | 0 |
| t_3_logarithms/t_3_2_1 | 16 | 16 (100.0%) | 10 | 0 | 0 | 0 | 0 | 0 | 0 |
| t_3_logarithms/t_3_2_2 | 13 | 13 (100.0%) | 11 | 0 | 0 | 0 | 0 | 0 | 0 |
| t_3_logarithms/t_3_2_3 | 6 | 6 (100.0%) | 5 | 0 | 0 | 0 | 0 | 0 | 0 |
| t_3_logarithms/t_3_3 | 27 | 25 (92.6%) | 16 | 0 | 0 | 1 | 1 | 0 | 0 |
| t_3_logarithms/t_3_4 | 32 | 27 (84.4%) | 16 | 0 | 0 | 1 | 4 | 0 | 0 |
| t_3_logarithms/t_3_5 | 16 | 15 (93.8%) | 9 | 0 | 0 | 0 | 1 | 0 | 0 |
| t_4_trig_functions/t_4_1_sine | 290 | 238 (82.1%) | 105 | 10 | 0 | 2 | 40 | 0 | 0 |
| t_4_trig_functions/t_4_2_cosine | 222 | 143 (64.4%) | 52 | 2 | 0 | 0 | 77 | 0 | 0 |
| t_4_trig_functions/t_4_3_tangent | 211 | 118 (55.9%) | 40 | 11 | 0 | 0 | 82 | 0 | 0 |
| t_4_trig_functions/t_4_4_cotangent | 18 | 16 (88.9%) | 5 | 0 | 0 | 0 | 2 | 0 | 0 |
| t_4_trig_functions/t_4_5_secant | 252 | 149 (59.1%) | 59 | 7 | 0 | 0 | 96 | 0 | 0 |
| t_4_trig_functions/t_4_6_cosecant | 15 | 13 (86.7%) | 6 | 1 | 0 | 0 | 1 | 0 | 0 |
| t_4_trig_functions/t_4_7_miscellaneous | 115 | 92 (80.0%) | 47 | 7 | 0 | 11 | 5 | 0 | 0 |
| t_5_inverse_trig_functions/t_5_1_inverse_sine | 70 | 58 (82.9%) | 38 | 4 | 0 | 3 | 5 | 0 | 0 |
| t_5_inverse_trig_functions/t_5_2_inverse_cosine | 19 | 19 (100.0%) | 9 | 0 | 0 | 0 | 0 | 0 | 0 |
| t_5_inverse_trig_functions/t_5_3_inverse_tangent | 106 | 90 (84.9%) | 41 | 5 | 0 | 1 | 10 | 0 | 0 |
| t_5_inverse_trig_functions/t_5_4_inverse_cotangent | 12 | 12 (100.0%) | 6 | 0 | 0 | 0 | 0 | 0 | 0 |
| t_5_inverse_trig_functions/t_5_5_inverse_secant | 11 | 9 (81.8%) | 4 | 0 | 0 | 1 | 1 | 0 | 0 |
| t_5_inverse_trig_functions/t_5_6_inverse_cosecant | 11 | 8 (72.7%) | 5 | 1 | 0 | 0 | 2 | 0 | 0 |
| t_6_hyperbolic_functions/t_6_1_hyperbolic_sine | 77 | 66 (85.7%) | 25 | 1 | 0 | 4 | 6 | 0 | 0 |
| t_6_hyperbolic_functions/t_6_2_hyperbolic_cosine | 41 | 36 (87.8%) | 16 | 1 | 0 | 2 | 2 | 0 | 0 |
| t_6_hyperbolic_functions/t_6_3_hyperbolic_tangent | 27 | 24 (88.9%) | 7 | 0 | 0 | 0 | 3 | 0 | 0 |
| t_6_hyperbolic_functions/t_6_4_hyperbolic_cotangent | 15 | 13 (86.7%) | 8 | 0 | 0 | 0 | 2 | 0 | 0 |
| t_6_hyperbolic_functions/t_6_5_hyperbolic_secant | 26 | 24 (92.3%) | 5 | 1 | 0 | 0 | 1 | 0 | 0 |
| t_6_hyperbolic_functions/t_6_6_hyperbolic_cosecant | 16 | 15 (93.8%) | 6 | 0 | 0 | 0 | 1 | 0 | 0 |
| t_6_hyperbolic_functions/t_6_7_miscellaneous | 52 | 47 (90.4%) | 24 | 1 | 0 | 3 | 1 | 0 | 0 |
| t_7_inverse_hyperbolic_functions/t_7_1_inverse_hyperbolic_sine | 57 | 51 (89.5%) | 29 | 1 | 0 | 0 | 5 | 0 | 0 |
| t_7_inverse_hyperbolic_functions/t_7_2_inverse_hyperbolic_cosine | 51 | 42 (82.4%) | 25 | 2 | 0 | 4 | 3 | 0 | 0 |
| t_7_inverse_hyperbolic_functions/t_7_3_inverse_hyperbolic_tangent | 131 | 119 (90.8%) | 61 | 3 | 0 | 1 | 8 | 0 | 0 |
| t_7_inverse_hyperbolic_functions/t_7_4_inverse_hyperbolic_cotangent | 62 | 56 (90.3%) | 31 | 3 | 0 | 0 | 3 | 0 | 0 |
| t_7_inverse_hyperbolic_functions/t_7_5_inverse_hyperbolic_secant | 15 | 9 (60.0%) | 3 | 0 | 0 | 2 | 4 | 0 | 0 |
| t_7_inverse_hyperbolic_functions/t_7_6_inverse_hyperbolic_cosecant | 12 | 8 (66.7%) | 3 | 0 | 0 | 1 | 3 | 0 | 0 |
| t_8_special_functions/t_8_1 | 16 | 16 (100.0%) | 4 | 0 | 0 | 0 | 0 | 0 | 0 |
| t_8_special_functions/t_8_10 | 3 | 0 (0.0%) | 0 | 0 | 0 | 0 | 0 | 0 | 3 |
| t_8_special_functions/t_8_2 | 11 | 11 (100.0%) | 2 | 0 | 0 | 0 | 0 | 0 | 0 |
| t_8_special_functions/t_8_3 | 10 | 9 (90.0%) | 4 | 0 | 0 | 0 | 1 | 0 | 0 |
| t_8_special_functions/t_8_4 | 7 | 7 (100.0%) | 2 | 0 | 0 | 0 | 0 | 0 | 0 |
| t_8_special_functions/t_8_5 | 7 | 6 (85.7%) | 2 | 0 | 0 | 0 | 1 | 0 | 0 |
| t_8_special_functions/t_8_6 | 11 | 11 (100.0%) | 7 | 0 | 0 | 0 | 0 | 0 | 0 |
| t_8_special_functions/t_8_7 | 1 | 1 (100.0%) | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| t_8_special_functions/t_8_8 | 10 | 10 (100.0%) | 4 | 0 | 0 | 0 | 0 | 0 | 0 |
| t_8_special_functions/t_8_9 | 20 | 0 (0.0%) | 0 | 0 | 0 | 0 | 0 | 0 | 20 |
| TOTAL | 3518 | 2914 (82.8%) | 1379 | 91 | 0 | 46 | 444 | 0 | 23 |
