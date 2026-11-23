# Scorecard 2026-11-23: MatchQ/ReplaceAll/Sum, FunctionOfQ, Known*IntegrandQ, DerivativeDivides, SubstFor

7282/7434 rules translated (was 7108). Sample: `--stride 20 --limit 3 --threads 6`. Baseline (2026-11-22): 706 correct (20.1%), 11 wrong, 1538 unevaluated, 1101 budget.

3518 cases of the Rubi test suite, 3 s each (1693s with 6 threads).

| section | cases | correct | optimal | unverified | wrong | unevaluated | budget | error | parse |
|---|---|---|---|---|---|---|---|---|---|
| t_1_algebraic_functions/t_1_1_binomial_products | 700 | 347 (49.6%) | 158 | 96 | 0 | 3 | 254 | 0 | 0 |
| t_1_algebraic_functions/t_1_2_trinomial_products | 516 | 161 (31.2%) | 62 | 37 | 0 | 2 | 316 | 0 | 0 |
| t_1_algebraic_functions/t_1_3_miscellaneous | 69 | 22 (31.9%) | 9 | 7 | 0 | 5 | 35 | 0 | 0 |
| t_2_exponentials/t_2_1 | 5 | 2 (40.0%) | 0 | 1 | 1 | 1 | 0 | 0 | 0 |
| t_2_exponentials/t_2_2 | 5 | 2 (40.0%) | 0 | 0 | 0 | 2 | 1 | 0 | 0 |
| t_2_exponentials/t_2_3 | 39 | 20 (51.3%) | 15 | 8 | 0 | 7 | 4 | 0 | 0 |
| t_3_logarithms/t_3_1_2 | 9 | 8 (88.9%) | 8 | 0 | 1 | 0 | 0 | 0 | 0 |
| t_3_logarithms/t_3_1_4 | 23 | 7 (30.4%) | 5 | 1 | 0 | 1 | 14 | 0 | 0 |
| t_3_logarithms/t_3_1_5 | 12 | 7 (58.3%) | 3 | 0 | 1 | 0 | 4 | 0 | 0 |
| t_3_logarithms/t_3_2_1 | 16 | 2 (12.5%) | 1 | 0 | 0 | 4 | 10 | 0 | 0 |
| t_3_logarithms/t_3_2_2 | 13 | 0 (0.0%) | 0 | 0 | 0 | 0 | 13 | 0 | 0 |
| t_3_logarithms/t_3_2_3 | 6 | 3 (50.0%) | 1 | 0 | 0 | 0 | 3 | 0 | 0 |
| t_3_logarithms/t_3_3 | 27 | 3 (11.1%) | 1 | 0 | 1 | 1 | 22 | 0 | 0 |
| t_3_logarithms/t_3_4 | 32 | 12 (37.5%) | 8 | 0 | 0 | 5 | 15 | 0 | 0 |
| t_3_logarithms/t_3_5 | 16 | 8 (50.0%) | 7 | 0 | 0 | 3 | 5 | 0 | 0 |
| t_4_trig_functions/t_4_1_sine | 290 | 124 (42.8%) | 50 | 12 | 3 | 36 | 115 | 0 | 0 |
| t_4_trig_functions/t_4_2_cosine | 222 | 58 (26.1%) | 21 | 5 | 1 | 16 | 142 | 0 | 0 |
| t_4_trig_functions/t_4_3_tangent | 211 | 43 (20.4%) | 14 | 7 | 0 | 10 | 151 | 0 | 0 |
| t_4_trig_functions/t_4_4_cotangent | 18 | 8 (44.4%) | 3 | 0 | 0 | 1 | 9 | 0 | 0 |
| t_4_trig_functions/t_4_5_secant | 252 | 47 (18.7%) | 19 | 10 | 0 | 23 | 172 | 0 | 0 |
| t_4_trig_functions/t_4_6_cosecant | 15 | 9 (60.0%) | 4 | 1 | 0 | 2 | 3 | 0 | 0 |
| t_4_trig_functions/t_4_7_miscellaneous | 115 | 46 (40.0%) | 29 | 6 | 0 | 29 | 34 | 0 | 0 |
| t_5_inverse_trig_functions/t_5_1_inverse_sine | 70 | 10 (14.3%) | 6 | 2 | 1 | 14 | 43 | 0 | 0 |
| t_5_inverse_trig_functions/t_5_2_inverse_cosine | 19 | 5 (26.3%) | 2 | 0 | 2 | 5 | 7 | 0 | 0 |
| t_5_inverse_trig_functions/t_5_3_inverse_tangent | 106 | 23 (21.7%) | 4 | 0 | 0 | 23 | 60 | 0 | 0 |
| t_5_inverse_trig_functions/t_5_4_inverse_cotangent | 12 | 6 (50.0%) | 2 | 0 | 0 | 1 | 5 | 0 | 0 |
| t_5_inverse_trig_functions/t_5_5_inverse_secant | 11 | 4 (36.4%) | 2 | 1 | 0 | 1 | 5 | 0 | 0 |
| t_5_inverse_trig_functions/t_5_6_inverse_cosecant | 11 | 1 (9.1%) | 1 | 3 | 0 | 0 | 7 | 0 | 0 |
| t_6_hyperbolic_functions/t_6_1_hyperbolic_sine | 77 | 22 (28.6%) | 8 | 4 | 2 | 20 | 29 | 0 | 0 |
| t_6_hyperbolic_functions/t_6_2_hyperbolic_cosine | 41 | 21 (51.2%) | 7 | 2 | 0 | 13 | 5 | 0 | 0 |
| t_6_hyperbolic_functions/t_6_3_hyperbolic_tangent | 27 | 9 (33.3%) | 2 | 2 | 0 | 4 | 12 | 0 | 0 |
| t_6_hyperbolic_functions/t_6_4_hyperbolic_cotangent | 15 | 3 (20.0%) | 2 | 2 | 0 | 2 | 8 | 0 | 0 |
| t_6_hyperbolic_functions/t_6_5_hyperbolic_secant | 26 | 12 (46.2%) | 1 | 2 | 0 | 4 | 8 | 0 | 0 |
| t_6_hyperbolic_functions/t_6_6_hyperbolic_cosecant | 16 | 6 (37.5%) | 3 | 2 | 0 | 4 | 4 | 0 | 0 |
| t_6_hyperbolic_functions/t_6_7_miscellaneous | 52 | 25 (48.1%) | 12 | 2 | 0 | 20 | 5 | 0 | 0 |
| t_7_inverse_hyperbolic_functions/t_7_1_inverse_hyperbolic_sine | 57 | 5 (8.8%) | 1 | 0 | 1 | 8 | 43 | 0 | 0 |
| t_7_inverse_hyperbolic_functions/t_7_2_inverse_hyperbolic_cosine | 51 | 1 (2.0%) | 0 | 0 | 1 | 7 | 42 | 0 | 0 |
| t_7_inverse_hyperbolic_functions/t_7_3_inverse_hyperbolic_tangent | 131 | 15 (11.5%) | 5 | 4 | 0 | 13 | 99 | 0 | 0 |
| t_7_inverse_hyperbolic_functions/t_7_4_inverse_hyperbolic_cotangent | 62 | 7 (11.3%) | 2 | 1 | 0 | 8 | 46 | 0 | 0 |
| t_7_inverse_hyperbolic_functions/t_7_5_inverse_hyperbolic_secant | 15 | 7 (46.7%) | 4 | 0 | 0 | 2 | 6 | 0 | 0 |
| t_7_inverse_hyperbolic_functions/t_7_6_inverse_hyperbolic_cosecant | 12 | 3 (25.0%) | 1 | 0 | 0 | 2 | 7 | 0 | 0 |
| t_8_special_functions/t_8_1 | 16 | 13 (81.2%) | 2 | 0 | 1 | 2 | 0 | 0 | 0 |
| t_8_special_functions/t_8_10 | 3 | 0 (0.0%) | 0 | 0 | 0 | 2 | 0 | 0 | 1 |
| t_8_special_functions/t_8_2 | 11 | 6 (54.5%) | 0 | 0 | 0 | 5 | 0 | 0 | 0 |
| t_8_special_functions/t_8_3 | 10 | 6 (60.0%) | 2 | 0 | 0 | 2 | 2 | 0 | 0 |
| t_8_special_functions/t_8_4 | 7 | 2 (28.6%) | 2 | 0 | 0 | 1 | 4 | 0 | 0 |
| t_8_special_functions/t_8_5 | 7 | 2 (28.6%) | 0 | 0 | 0 | 3 | 2 | 0 | 0 |
| t_8_special_functions/t_8_6 | 11 | 4 (36.4%) | 3 | 1 | 0 | 3 | 3 | 0 | 0 |
| t_8_special_functions/t_8_7 | 1 | 1 (100.0%) | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| t_8_special_functions/t_8_8 | 10 | 5 (50.0%) | 2 | 1 | 0 | 0 | 4 | 0 | 0 |
| t_8_special_functions/t_8_9 | 20 | 0 (0.0%) | 0 | 0 | 0 | 0 | 0 | 0 | 20 |
| TOTAL | 3518 | 1163 (33.1%) | 494 | 220 | 16 | 320 | 1778 | 0 | 21 |
