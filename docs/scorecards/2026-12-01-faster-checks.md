# Scorecard 2026-12-01: faster matching and checks

Sample: `--stride 20 --limit 3 --threads 4 --mem-gb 7`, backtracking. Since 2026-11-30-sympy-bump.md (2934 correct, 83.4%): the constraint cache keyed on the matcher's bindings with omnimatch's Expr hashing once (omnimatch 083c2ca), sympy-extras-core 8726a7d8 (hyper near the poles of hypercomb, tuples and hyper in the parser), powers of equal bases merged in the matcher's subject as in Mathematica, a double-precision zero test before the reliable one, DerivativeDivides cached.

3518 cases of the Rubi test suite, 3 s of CPU each (8s with 4 threads; 0 budget cases starved by the load ran again with a longer wall-clock limit).

| section | cases | correct | optimal | unverified | wrong | unevaluated | budget | error | parse |
|---|---|---|---|---|---|---|---|---|---|
| t_1_algebraic_functions/t_1_1_binomial_products | 700 | 661 (94.4%) | 353 | 1 | 0 | 1 | 37 | 0 | 0 |
| t_1_algebraic_functions/t_1_2_trinomial_products | 516 | 495 (95.9%) | 195 | 0 | 0 | 2 | 19 | 0 | 0 |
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
| t_4_trig_functions/t_4_1_sine | 290 | 256 (88.3%) | 114 | 2 | 0 | 2 | 30 | 0 | 0 |
| t_4_trig_functions/t_4_2_cosine | 222 | 169 (76.1%) | 55 | 2 | 0 | 0 | 51 | 0 | 0 |
| t_4_trig_functions/t_4_3_tangent | 211 | 145 (68.7%) | 46 | 2 | 0 | 0 | 64 | 0 | 0 |
| t_4_trig_functions/t_4_4_cotangent | 18 | 16 (88.9%) | 5 | 0 | 0 | 0 | 2 | 0 | 0 |
| t_4_trig_functions/t_4_5_secant | 252 | 178 (70.6%) | 60 | 2 | 0 | 0 | 72 | 0 | 0 |
| t_4_trig_functions/t_4_6_cosecant | 15 | 15 (100.0%) | 7 | 0 | 0 | 0 | 0 | 0 | 0 |
| t_4_trig_functions/t_4_7_miscellaneous | 115 | 100 (87.0%) | 45 | 0 | 0 | 11 | 4 | 0 | 0 |
| t_5_inverse_trig_functions/t_5_1_inverse_sine | 70 | 59 (84.3%) | 39 | 3 | 0 | 3 | 5 | 0 | 0 |
| t_5_inverse_trig_functions/t_5_2_inverse_cosine | 19 | 19 (100.0%) | 10 | 0 | 0 | 0 | 0 | 0 | 0 |
| t_5_inverse_trig_functions/t_5_3_inverse_tangent | 106 | 93 (87.7%) | 45 | 5 | 0 | 1 | 7 | 0 | 0 |
| t_5_inverse_trig_functions/t_5_4_inverse_cotangent | 12 | 12 (100.0%) | 6 | 0 | 0 | 0 | 0 | 0 | 0 |
| t_5_inverse_trig_functions/t_5_5_inverse_secant | 11 | 9 (81.8%) | 4 | 0 | 0 | 1 | 1 | 0 | 0 |
| t_5_inverse_trig_functions/t_5_6_inverse_cosecant | 11 | 8 (72.7%) | 5 | 1 | 0 | 0 | 2 | 0 | 0 |
| t_6_hyperbolic_functions/t_6_1_hyperbolic_sine | 77 | 66 (85.7%) | 25 | 0 | 0 | 4 | 7 | 0 | 0 |
| t_6_hyperbolic_functions/t_6_2_hyperbolic_cosine | 41 | 37 (90.2%) | 17 | 0 | 0 | 2 | 2 | 0 | 0 |
| t_6_hyperbolic_functions/t_6_3_hyperbolic_tangent | 27 | 26 (96.3%) | 7 | 0 | 0 | 0 | 1 | 0 | 0 |
| t_6_hyperbolic_functions/t_6_4_hyperbolic_cotangent | 15 | 13 (86.7%) | 8 | 0 | 0 | 0 | 2 | 0 | 0 |
| t_6_hyperbolic_functions/t_6_5_hyperbolic_secant | 26 | 26 (100.0%) | 6 | 0 | 0 | 0 | 0 | 0 | 0 |
| t_6_hyperbolic_functions/t_6_6_hyperbolic_cosecant | 16 | 15 (93.8%) | 6 | 0 | 0 | 0 | 1 | 0 | 0 |
| t_6_hyperbolic_functions/t_6_7_miscellaneous | 52 | 49 (94.2%) | 24 | 0 | 0 | 3 | 0 | 0 | 0 |
| t_7_inverse_hyperbolic_functions/t_7_1_inverse_hyperbolic_sine | 57 | 52 (91.2%) | 30 | 0 | 0 | 1 | 4 | 0 | 0 |
| t_7_inverse_hyperbolic_functions/t_7_2_inverse_hyperbolic_cosine | 51 | 44 (86.3%) | 26 | 0 | 0 | 4 | 3 | 0 | 0 |
| t_7_inverse_hyperbolic_functions/t_7_3_inverse_hyperbolic_tangent | 131 | 124 (94.7%) | 68 | 0 | 0 | 1 | 6 | 0 | 0 |
| t_7_inverse_hyperbolic_functions/t_7_4_inverse_hyperbolic_cotangent | 62 | 59 (95.2%) | 31 | 0 | 0 | 0 | 3 | 0 | 0 |
| t_7_inverse_hyperbolic_functions/t_7_5_inverse_hyperbolic_secant | 15 | 10 (66.7%) | 4 | 0 | 0 | 2 | 3 | 0 | 0 |
| t_7_inverse_hyperbolic_functions/t_7_6_inverse_hyperbolic_cosecant | 12 | 8 (66.7%) | 3 | 0 | 0 | 1 | 3 | 0 | 0 |
| t_8_special_functions/t_8_1 | 16 | 16 (100.0%) | 5 | 0 | 0 | 0 | 0 | 0 | 0 |
| t_8_special_functions/t_8_10 | 3 | 0 (0.0%) | 0 | 0 | 0 | 0 | 0 | 0 | 3 |
| t_8_special_functions/t_8_2 | 11 | 11 (100.0%) | 3 | 0 | 0 | 0 | 0 | 0 | 0 |
| t_8_special_functions/t_8_3 | 10 | 10 (100.0%) | 5 | 0 | 0 | 0 | 0 | 0 | 0 |
| t_8_special_functions/t_8_4 | 7 | 7 (100.0%) | 2 | 0 | 0 | 0 | 0 | 0 | 0 |
| t_8_special_functions/t_8_5 | 7 | 6 (85.7%) | 2 | 0 | 0 | 0 | 1 | 0 | 0 |
| t_8_special_functions/t_8_6 | 11 | 11 (100.0%) | 7 | 0 | 0 | 0 | 0 | 0 | 0 |
| t_8_special_functions/t_8_7 | 1 | 1 (100.0%) | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| t_8_special_functions/t_8_8 | 10 | 10 (100.0%) | 4 | 0 | 0 | 0 | 0 | 0 | 0 |
| t_8_special_functions/t_8_9 | 20 | 20 (100.0%) | 17 | 0 | 0 | 0 | 0 | 0 | 0 |
| TOTAL | 3518 | 3119 (88.7%) | 1460 | 18 | 0 | 44 | 334 | 0 | 3 |
