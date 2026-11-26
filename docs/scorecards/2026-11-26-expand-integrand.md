# Scorecard 2026-11-26 (3): Rubi's ExpandIntegrand

Sample: `--stride 20 --limit 3 --threads 4 --mem-gb 7`, backtracking, idle machine. All 45 ExpandIntegrand clauses and their helpers (MergeMonomials, ExpandCleanup, SmartApart, ExpandBinomial, Rt inside ExpandIntegrand, ...). Previous (2026-11-26-inert-trig.md): 2003 correct (56.9%), 807 optimal, 0 wrong, 1148 budget. 201 cases became correct, 39 stopped being correct (35 budget, 4 unevaluated).

3518 cases of the Rubi test suite, 3 s of CPU each (386s with 4 threads; 0 budget cases starved by the load ran again with a longer wall-clock limit).

| section | cases | correct | optimal | unverified | wrong | unevaluated | budget | error | parse |
|---|---|---|---|---|---|---|---|---|---|
| t_1_algebraic_functions/t_1_1_binomial_products | 700 | 530 (75.7%) | 277 | 36 | 0 | 3 | 131 | 0 | 0 |
| t_1_algebraic_functions/t_1_2_trinomial_products | 516 | 324 (62.8%) | 137 | 21 | 0 | 4 | 167 | 0 | 0 |
| t_1_algebraic_functions/t_1_3_miscellaneous | 69 | 54 (78.3%) | 27 | 1 | 0 | 3 | 11 | 0 | 0 |
| t_2_exponentials/t_2_1 | 5 | 5 (100.0%) | 2 | 0 | 0 | 0 | 0 | 0 | 0 |
| t_2_exponentials/t_2_2 | 5 | 3 (60.0%) | 0 | 0 | 0 | 2 | 0 | 0 | 0 |
| t_2_exponentials/t_2_3 | 39 | 35 (89.7%) | 27 | 0 | 0 | 4 | 0 | 0 | 0 |
| t_3_logarithms/t_3_1_2 | 9 | 9 (100.0%) | 8 | 0 | 0 | 0 | 0 | 0 | 0 |
| t_3_logarithms/t_3_1_4 | 23 | 16 (69.6%) | 10 | 1 | 0 | 3 | 3 | 0 | 0 |
| t_3_logarithms/t_3_1_5 | 12 | 9 (75.0%) | 4 | 0 | 0 | 1 | 2 | 0 | 0 |
| t_3_logarithms/t_3_2_1 | 16 | 10 (62.5%) | 6 | 0 | 0 | 4 | 2 | 0 | 0 |
| t_3_logarithms/t_3_2_2 | 13 | 9 (69.2%) | 8 | 0 | 0 | 0 | 4 | 0 | 0 |
| t_3_logarithms/t_3_2_3 | 6 | 5 (83.3%) | 4 | 0 | 0 | 0 | 1 | 0 | 0 |
| t_3_logarithms/t_3_3 | 27 | 14 (51.9%) | 6 | 0 | 0 | 7 | 6 | 0 | 0 |
| t_3_logarithms/t_3_4 | 32 | 18 (56.2%) | 12 | 0 | 0 | 2 | 12 | 0 | 0 |
| t_3_logarithms/t_3_5 | 16 | 14 (87.5%) | 11 | 0 | 0 | 1 | 1 | 0 | 0 |
| t_4_trig_functions/t_4_1_sine | 290 | 196 (67.6%) | 85 | 14 | 0 | 9 | 71 | 0 | 0 |
| t_4_trig_functions/t_4_2_cosine | 222 | 115 (51.8%) | 38 | 5 | 0 | 5 | 97 | 0 | 0 |
| t_4_trig_functions/t_4_3_tangent | 211 | 93 (44.1%) | 26 | 11 | 0 | 2 | 105 | 0 | 0 |
| t_4_trig_functions/t_4_4_cotangent | 18 | 12 (66.7%) | 3 | 0 | 0 | 1 | 5 | 0 | 0 |
| t_4_trig_functions/t_4_5_secant | 252 | 103 (40.9%) | 34 | 16 | 0 | 7 | 126 | 0 | 0 |
| t_4_trig_functions/t_4_6_cosecant | 15 | 12 (80.0%) | 6 | 1 | 0 | 0 | 2 | 0 | 0 |
| t_4_trig_functions/t_4_7_miscellaneous | 115 | 77 (67.0%) | 40 | 7 | 0 | 16 | 15 | 0 | 0 |
| t_5_inverse_trig_functions/t_5_1_inverse_sine | 70 | 32 (45.7%) | 21 | 4 | 0 | 10 | 24 | 0 | 0 |
| t_5_inverse_trig_functions/t_5_2_inverse_cosine | 19 | 12 (63.2%) | 4 | 0 | 0 | 4 | 3 | 0 | 0 |
| t_5_inverse_trig_functions/t_5_3_inverse_tangent | 106 | 43 (40.6%) | 14 | 4 | 0 | 25 | 34 | 0 | 0 |
| t_5_inverse_trig_functions/t_5_4_inverse_cotangent | 12 | 9 (75.0%) | 4 | 1 | 0 | 1 | 1 | 0 | 0 |
| t_5_inverse_trig_functions/t_5_5_inverse_secant | 11 | 5 (45.5%) | 1 | 0 | 0 | 1 | 5 | 0 | 0 |
| t_5_inverse_trig_functions/t_5_6_inverse_cosecant | 11 | 2 (18.2%) | 1 | 3 | 0 | 1 | 5 | 0 | 0 |
| t_6_hyperbolic_functions/t_6_1_hyperbolic_sine | 77 | 49 (63.6%) | 17 | 4 | 0 | 13 | 11 | 0 | 0 |
| t_6_hyperbolic_functions/t_6_2_hyperbolic_cosine | 41 | 26 (63.4%) | 10 | 2 | 0 | 7 | 6 | 0 | 0 |
| t_6_hyperbolic_functions/t_6_3_hyperbolic_tangent | 27 | 17 (63.0%) | 4 | 0 | 0 | 1 | 9 | 0 | 0 |
| t_6_hyperbolic_functions/t_6_4_hyperbolic_cotangent | 15 | 9 (60.0%) | 6 | 0 | 0 | 1 | 5 | 0 | 0 |
| t_6_hyperbolic_functions/t_6_5_hyperbolic_secant | 26 | 22 (84.6%) | 3 | 1 | 0 | 2 | 1 | 0 | 0 |
| t_6_hyperbolic_functions/t_6_6_hyperbolic_cosecant | 16 | 13 (81.2%) | 3 | 0 | 0 | 1 | 2 | 0 | 0 |
| t_6_hyperbolic_functions/t_6_7_miscellaneous | 52 | 37 (71.2%) | 18 | 0 | 0 | 12 | 3 | 0 | 0 |
| t_7_inverse_hyperbolic_functions/t_7_1_inverse_hyperbolic_sine | 57 | 26 (45.6%) | 13 | 1 | 0 | 9 | 21 | 0 | 0 |
| t_7_inverse_hyperbolic_functions/t_7_2_inverse_hyperbolic_cosine | 51 | 18 (35.3%) | 8 | 2 | 0 | 9 | 22 | 0 | 0 |
| t_7_inverse_hyperbolic_functions/t_7_3_inverse_hyperbolic_tangent | 131 | 78 (59.5%) | 35 | 3 | 0 | 8 | 42 | 0 | 0 |
| t_7_inverse_hyperbolic_functions/t_7_4_inverse_hyperbolic_cotangent | 62 | 40 (64.5%) | 21 | 1 | 0 | 2 | 19 | 0 | 0 |
| t_7_inverse_hyperbolic_functions/t_7_5_inverse_hyperbolic_secant | 15 | 8 (53.3%) | 4 | 0 | 0 | 1 | 6 | 0 | 0 |
| t_7_inverse_hyperbolic_functions/t_7_6_inverse_hyperbolic_cosecant | 12 | 6 (50.0%) | 2 | 0 | 0 | 4 | 2 | 0 | 0 |
| t_8_special_functions/t_8_1 | 16 | 14 (87.5%) | 3 | 0 | 0 | 2 | 0 | 0 | 0 |
| t_8_special_functions/t_8_10 | 3 | 0 (0.0%) | 0 | 0 | 0 | 0 | 0 | 0 | 3 |
| t_8_special_functions/t_8_2 | 11 | 6 (54.5%) | 0 | 0 | 0 | 5 | 0 | 0 | 0 |
| t_8_special_functions/t_8_3 | 10 | 7 (70.0%) | 2 | 0 | 0 | 2 | 1 | 0 | 0 |
| t_8_special_functions/t_8_4 | 7 | 3 (42.9%) | 2 | 0 | 0 | 1 | 3 | 0 | 0 |
| t_8_special_functions/t_8_5 | 7 | 3 (42.9%) | 1 | 0 | 0 | 4 | 0 | 0 | 0 |
| t_8_special_functions/t_8_6 | 11 | 9 (81.8%) | 5 | 0 | 0 | 2 | 0 | 0 | 0 |
| t_8_special_functions/t_8_7 | 1 | 1 (100.0%) | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| t_8_special_functions/t_8_8 | 10 | 7 (70.0%) | 3 | 2 | 0 | 0 | 1 | 0 | 0 |
| t_8_special_functions/t_8_9 | 20 | 0 (0.0%) | 0 | 0 | 0 | 0 | 0 | 0 | 20 |
| TOTAL | 3518 | 2165 (61.5%) | 976 | 141 | 0 | 202 | 987 | 0 | 23 |
