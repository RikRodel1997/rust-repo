import pytest
from runner import Runner

runner = Runner("files/05")

execution_tests = {
    # "null_then_return.c": 0,
    # "empty_function_body.c": 0,
    # "short_circuit_or.c": 0,
    # "assignment_in_initializer.c": 0,
    # "non_short_circuit_or.c": 1,
    # "null_statement.c": 0,
    # "short_circuit_and_fail.c": 0,
    # "local_var_missing_return.c": 0,
    # "exp_then_declaration.c": 1,
    # "add_variables.c": 3,
    # "assign_val_in_initializer.c": 5,
    # "assignment_lowest_precedence.c": 1,
    # "allocate_temps_and_vars.c": 1,
    # "use_assignment_result.c": 4,
    # "use_val_in_own_initializer.c": 0,
    # "unused_exp.c": 0,
    # "return_var.c": 2,
    # "mixed_precedence_assignment.c": 4,
    "assign.c": 2,
    # "bitwise_shiftr_assign.c": 7,
    # "bitwise_shiftl_variable.c": 4,
    # "compound_bitwise_and.c": 2,
    # "compound_minus.c": 2,
    # "compound_multiply.c": 2,
    # "compound_bitwise_xor.c": 2,
    # "compound_bitwise_or.c": 1,
    # "compound_assignment_chained.c": 1,
    # "compound_divide.c": 2,
    # "compound_bitwise_shiftr.c": 2,
    # "compound_assignment_use_result.c": 1,
    # "compound_bitwise_shiftl.c": 8,
    # "compound_plus.c": 4,
    # "compound_mod.c": 2,
    # "bitwise_in_initializer.c": 1,
    # "compound_assignment_lowest_precedence.c": 1,
    # "bitwise_ops_vars.c": 9,
    # "compound_bitwise_chained.c": 1,
    # "compound_bitwise_assignment_lowest_precedence.c": 1,
    # "prefix_incr_and_decr.c": 1,
    # "postfix_incr_and_decr.c": 1,
    # "postfix_precedence.c": 1,
    # "incr_parenthesized.c": 1,
    # "incr_in_binary_expr.c": 1,
    # "incr_expression_statement.c": 1,
    # "kw_var_names.c": 5,
}


@pytest.mark.parametrize("input,exit_code", [test for test in execution_tests.items()])
def test_chapter_05(input: str, exit_code: int):
    runner.test_asm_execution(input, exit_code)
