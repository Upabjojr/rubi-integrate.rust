# Scorecard 2026-11-23 (2): Mathematica-style Expand, Gamma[a, z] as uppergamma, CPU-time budget

Sample: `--stride 20 --limit 3 --threads 4`; the limit is now of CPU time (a case starved by the machine's load runs again with a longer wall-clock limit). Previous (2026-11-23-functionof.md): 1163 correct (33.1%), 494 optimal, 16 wrong, 1778 budget.

3518 cases of the Rubi test suite, 3 s of CPU each (3561s with 4 threads; 513 budget cases starved by the load ran again with a longer wall-clock limit).

| section | cases | correct | optimal | unverified | wrong | unevaluated | budget | error | parse |
|---|---|---|---|---|---|---|---|---|---|
| t_1_algebraic_functions/t_1_1_binomial_products | 700 | 365 (52.1%) | 170 | 93 | 0 | 3 | 239 | 0 | 0 |
| t_1_algebraic_functions/t_1_2_trinomial_products | 516 | 170 (32.9%) | 71 | 36 | 0 | 2 | 308 | 0 | 0 |
| t_1_algebraic_functions/t_1_3_miscellaneous | 69 | 24 (34.8%) | 11 | 6 | 0 | 5 | 34 | 0 | 0 |
| t_2_exponentials/t_2_1 | 5 | 4 (80.0%) | 1 | 0 | 0 | 1 | 0 | 0 | 0 |
| t_2_exponentials/t_2_2 | 5 | 1 (20.0%) | 0 | 0 | 0 | 2 | 2 | 0 | 0 |
| t_2_exponentials/t_2_3 | 39 | 28 (71.8%) | 21 | 1 | 0 | 7 | 3 | 0 | 0 |
| t_3_logarithms/t_3_1_2 | 9 | 9 (100.0%) | 8 | 0 | 0 | 0 | 0 | 0 | 0 |
| t_3_logarithms/t_3_1_4 | 23 | 6 (26.1%) | 5 | 1 | 0 | 1 | 15 | 0 | 0 |
| t_3_logarithms/t_3_1_5 | 12 | 7 (58.3%) | 3 | 0 | 1 | 0 | 4 | 0 | 0 |
| t_3_logarithms/t_3_2_1 | 16 | 1 (6.2%) | 1 | 0 | 0 | 4 | 11 | 0 | 0 |
| t_3_logarithms/t_3_2_2 | 13 | 0 (0.0%) | 0 | 0 | 0 | 0 | 13 | 0 | 0 |
| t_3_logarithms/t_3_2_3 | 6 | 1 (16.7%) | 1 | 0 | 0 | 0 | 5 | 0 | 0 |
| t_3_logarithms/t_3_3 | 27 | 3 (11.1%) | 1 | 0 | 0 | 2 | 22 | 0 | 0 |
| t_3_logarithms/t_3_4 | 32 | 13 (40.6%) | 8 | 0 | 0 | 5 | 14 | 0 | 0 |
| t_3_logarithms/t_3_5 | 16 | 9 (56.2%) | 8 | 0 | 0 | 3 | 4 | 0 | 0 |
| t_4_trig_functions/t_4_1_sine | 290 | 132 (45.5%) | 58 | 9 | 0 | 40 | 109 | 0 | 0 |
| t_4_trig_functions/t_4_2_cosine | 222 | 60 (27.0%) | 22 | 4 | 0 | 15 | 143 | 0 | 0 |
| t_4_trig_functions/t_4_3_tangent | 211 | 43 (20.4%) | 14 | 7 | 0 | 14 | 147 | 0 | 0 |
| t_4_trig_functions/t_4_4_cotangent | 18 | 8 (44.4%) | 3 | 0 | 0 | 1 | 9 | 0 | 0 |
| t_4_trig_functions/t_4_5_secant | 252 | 48 (19.0%) | 20 | 8 | 0 | 27 | 169 | 0 | 0 |
| t_4_trig_functions/t_4_6_cosecant | 15 | 10 (66.7%) | 4 | 1 | 0 | 2 | 2 | 0 | 0 |
| t_4_trig_functions/t_4_7_miscellaneous | 115 | 48 (41.7%) | 30 | 6 | 0 | 31 | 30 | 0 | 0 |
| t_5_inverse_trig_functions/t_5_1_inverse_sine | 70 | 10 (14.3%) | 6 | 2 | 0 | 13 | 45 | 0 | 0 |
| t_5_inverse_trig_functions/t_5_2_inverse_cosine | 19 | 7 (36.8%) | 2 | 0 | 0 | 5 | 7 | 0 | 0 |
| t_5_inverse_trig_functions/t_5_3_inverse_tangent | 106 | 19 (17.9%) | 3 | 0 | 0 | 25 | 62 | 0 | 0 |
| t_5_inverse_trig_functions/t_5_4_inverse_cotangent | 12 | 5 (41.7%) | 2 | 0 | 0 | 1 | 6 | 0 | 0 |
| t_5_inverse_trig_functions/t_5_5_inverse_secant | 11 | 3 (27.3%) | 2 | 1 | 0 | 1 | 6 | 0 | 0 |
| t_5_inverse_trig_functions/t_5_6_inverse_cosecant | 11 | 1 (9.1%) | 1 | 3 | 0 | 0 | 7 | 0 | 0 |
| t_6_hyperbolic_functions/t_6_1_hyperbolic_sine | 77 | 25 (32.5%) | 9 | 2 | 0 | 19 | 31 | 0 | 0 |
| t_6_hyperbolic_functions/t_6_2_hyperbolic_cosine | 41 | 20 (48.8%) | 7 | 2 | 0 | 12 | 7 | 0 | 0 |
| t_6_hyperbolic_functions/t_6_3_hyperbolic_tangent | 27 | 9 (33.3%) | 2 | 1 | 0 | 3 | 14 | 0 | 0 |
| t_6_hyperbolic_functions/t_6_4_hyperbolic_cotangent | 15 | 3 (20.0%) | 2 | 2 | 0 | 2 | 8 | 0 | 0 |
| t_6_hyperbolic_functions/t_6_5_hyperbolic_secant | 26 | 12 (46.2%) | 1 | 2 | 0 | 4 | 8 | 0 | 0 |
| t_6_hyperbolic_functions/t_6_6_hyperbolic_cosecant | 16 | 7 (43.8%) | 3 | 1 | 0 | 4 | 4 | 0 | 0 |
| t_6_hyperbolic_functions/t_6_7_miscellaneous | 52 | 25 (48.1%) | 12 | 2 | 0 | 20 | 5 | 0 | 0 |
| t_7_inverse_hyperbolic_functions/t_7_1_inverse_hyperbolic_sine | 57 | 10 (17.5%) | 3 | 0 | 0 | 12 | 35 | 0 | 0 |
| t_7_inverse_hyperbolic_functions/t_7_2_inverse_hyperbolic_cosine | 51 | 4 (7.8%) | 0 | 0 | 0 | 9 | 38 | 0 | 0 |
| t_7_inverse_hyperbolic_functions/t_7_3_inverse_hyperbolic_tangent | 131 | 32 (24.4%) | 12 | 9 | 0 | 16 | 74 | 0 | 0 |
| t_7_inverse_hyperbolic_functions/t_7_4_inverse_hyperbolic_cotangent | 62 | 15 (24.2%) | 5 | 2 | 0 | 8 | 37 | 0 | 0 |
| t_7_inverse_hyperbolic_functions/t_7_5_inverse_hyperbolic_secant | 15 | 6 (40.0%) | 3 | 0 | 0 | 2 | 7 | 0 | 0 |
| t_7_inverse_hyperbolic_functions/t_7_6_inverse_hyperbolic_cosecant | 12 | 3 (25.0%) | 1 | 0 | 0 | 2 | 7 | 0 | 0 |
| t_8_special_functions/t_8_1 | 16 | 13 (81.2%) | 2 | 0 | 1 | 2 | 0 | 0 | 0 |
| t_8_special_functions/t_8_10 | 3 | 0 (0.0%) | 0 | 0 | 0 | 2 | 0 | 0 | 1 |
| t_8_special_functions/t_8_2 | 11 | 6 (54.5%) | 0 | 0 | 0 | 5 | 0 | 0 | 0 |
| t_8_special_functions/t_8_3 | 10 | 6 (60.0%) | 2 | 0 | 0 | 2 | 2 | 0 | 0 |
| t_8_special_functions/t_8_4 | 7 | 2 (28.6%) | 2 | 0 | 0 | 3 | 2 | 0 | 0 |
| t_8_special_functions/t_8_5 | 7 | 2 (28.6%) | 0 | 0 | 0 | 5 | 0 | 0 | 0 |
| t_8_special_functions/t_8_6 | 11 | 6 (54.5%) | 5 | 0 | 0 | 3 | 2 | 0 | 0 |
| t_8_special_functions/t_8_7 | 1 | 1 (100.0%) | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| t_8_special_functions/t_8_8 | 10 | 5 (50.0%) | 2 | 1 | 0 | 1 | 3 | 0 | 0 |
| t_8_special_functions/t_8_9 | 20 | 0 (0.0%) | 0 | 0 | 0 | 0 | 0 | 0 | 20 |
| TOTAL | 3518 | 1247 (35.4%) | 549 | 202 | 2 | 346 | 1700 | 0 | 21 |
