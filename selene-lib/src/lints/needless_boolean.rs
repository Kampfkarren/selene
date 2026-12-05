use super::*;
use crate::ast_util::{range, strip_parentheses};
use std::{collections::HashSet, convert::Infallible};

use full_moon::{
    ast::{self, Ast, BinOp, UnOp},
    tokenizer::{Symbol, TokenType},
    visitors::Visitor,
};

pub struct NeedlessBooleanLint;

impl Lint for NeedlessBooleanLint {
    type Config = ();
    type Error = Infallible;

    const SEVERITY: Severity = Severity::Warning;
    const LINT_TYPE: LintType = LintType::Style;

    fn new(_: Self::Config) -> Result<Self, Self::Error> {
        Ok(NeedlessBooleanLint)
    }

    fn pass(&self, ast: &Ast, _: &Context, _: &AstContext) -> Vec<Diagnostic> {
        let mut visitor = NeedlessBooleanVisitor {
            needless_booleans: Vec::new(),
            operand_ranges: HashSet::new(),
        };

        visitor.visit_ast(ast);

        visitor
            .needless_booleans
            .into_iter()
            .map(|needless_boolean| {
                Diagnostic::new_complete(
                    "needless_boolean",
                    if needless_boolean.negated {
                        "this if expression can be simplified to the negation of its condition"
                            .to_owned()
                    } else {
                        "this if expression can be simplified to its condition".to_owned()
                    },
                    Label::new(needless_boolean.range),
                    vec![format!("try: {}", needless_boolean.replacement)],
                    Vec::new(),
                )
            })
            .collect()
    }
}

struct NeedlessBoolean {
    range: (usize, usize),
    negated: bool,
    replacement: String,
}

struct NeedlessBooleanVisitor {
    needless_booleans: Vec<NeedlessBoolean>,
    // If expressions used directly as the operand of an operator, such as `not if ...` or
    // `a == if ...`. Their replacement needs parentheses to keep the same meaning.
    operand_ranges: HashSet<(usize, usize)>,
}

fn boolean_literal(expression: &ast::Expression) -> Option<bool> {
    if let ast::Expression::Symbol(token) = strip_parentheses(expression) {
        match token.token().token_type() {
            TokenType::Symbol {
                symbol: Symbol::True,
            } => Some(true),
            TokenType::Symbol {
                symbol: Symbol::False,
            } => Some(false),
            _ => None,
        }
    } else {
        None
    }
}

// Only expressions that are a boolean no matter what their operands are.
// Variables and calls are left alone, since they can be nil or any other value.
fn is_always_boolean(expression: &ast::Expression) -> bool {
    match expression {
        ast::Expression::Parentheses { expression, .. } => is_always_boolean(expression),

        ast::Expression::UnaryOperator {
            unop: UnOp::Not(_), ..
        } => true,

        ast::Expression::BinaryOperator { lhs, binop, rhs } => match binop {
            BinOp::TwoEqual(_)
            | BinOp::TildeEqual(_)
            | BinOp::LessThan(_)
            | BinOp::LessThanEqual(_)
            | BinOp::GreaterThan(_)
            | BinOp::GreaterThanEqual(_) => true,

            BinOp::And(_) | BinOp::Or(_) => is_always_boolean(lhs) && is_always_boolean(rhs),

            _ => false,
        },

        _ => boolean_literal(expression).is_some(),
    }
}

impl Visitor for NeedlessBooleanVisitor {
    fn visit_expression(&mut self, node: &ast::Expression) {
        let operands: Vec<&ast::Expression> = match node {
            ast::Expression::UnaryOperator { expression, .. } => vec![expression],
            ast::Expression::BinaryOperator { lhs, rhs, .. } => vec![lhs, rhs],
            _ => return,
        };

        for operand in operands {
            if let ast::Expression::IfExpression(if_expression) = operand {
                self.operand_ranges.insert(range(if_expression));
            }
        }
    }

    fn visit_if_expression(&mut self, node: &ast::luau::IfExpression) {
        if node.binding().is_some() || node.else_if_expressions().is_some() {
            return;
        }

        let condition = node.condition();

        if !is_always_boolean(condition) {
            return;
        }

        let negated = match (
            boolean_literal(node.if_expression()),
            boolean_literal(node.else_expression()),
        ) {
            (Some(true), Some(false)) => false,
            (Some(false), Some(true)) => true,
            _ => return,
        };

        let condition = strip_parentheses(condition);
        let text = |expression: &ast::Expression| expression.to_string().trim().to_owned();

        let replacement = match condition {
            _ if !negated => text(condition),

            // `if not (x == y) then false else true` is just `x == y`
            ast::Expression::UnaryOperator {
                unop: UnOp::Not(_),
                expression,
            } if is_always_boolean(expression) => text(strip_parentheses(expression)),

            ast::Expression::BinaryOperator { .. } => format!("not ({})", text(condition)),

            _ => format!("not {}", text(condition)),
        };

        let range = range(node);

        let replacement = if self.operand_ranges.contains(&range) {
            format!("({replacement})")
        } else {
            replacement
        };

        self.needless_booleans.push(NeedlessBoolean {
            range,
            negated,
            replacement,
        });
    }
}

#[cfg(test)]
mod tests {
    use super::{super::test_util::*, *};

    #[test]
    fn test_needless_boolean() {
        test_lint_config(
            NeedlessBooleanLint::new(()).unwrap(),
            "needless_boolean",
            "needless_boolean",
            TestUtilConfig::luau(),
        );
    }
}
