use super::*;
use crate::ast_util::{name_paths::name_path_from_prefix_suffix, range, strip_parentheses};
use std::convert::Infallible;

use full_moon::{
    ast::{self, Ast},
    node::Node,
    visitors::Visitor,
};

pub struct SuspiciousTableRemoveLint;

impl Lint for SuspiciousTableRemoveLint {
    type Config = ();
    type Error = Infallible;

    const SEVERITY: Severity = Severity::Warning;
    const LINT_TYPE: LintType = LintType::Correctness;

    fn new(_: Self::Config) -> Result<Self, Self::Error> {
        Ok(SuspiciousTableRemoveLint)
    }

    fn pass(&self, ast: &Ast, context: &Context, ast_context: &AstContext) -> Vec<Diagnostic> {
        if context
            .standard_library
            .find_global(&["table", "find"])
            .is_none()
        {
            return Vec::new();
        }

        let mut visitor = SuspiciousTableRemoveVisitor {
            matches: Vec::new(),
            scope_manager: &ast_context.scope_manager,
        };

        visitor.visit_ast(ast);

        visitor
            .matches
            .into_iter()
            .map(|table_remove| {
                Diagnostic::new_complete(
                    "suspicious_table_remove",
                    "this removes the last element if `table.find` finds nothing".to_owned(),
                    Label::new(table_remove.range),
                    vec![
                        "help: store the result of `table.find`, and only call `table.remove` if it is not nil"
                            .to_owned(),
                    ],
                    vec![Label::new_with_message(
                        table_remove.find_range,
                        "this can be nil".to_owned(),
                    )],
                )
            })
            .collect()
    }
}

struct SuspiciousTableRemove {
    range: (usize, usize),
    find_range: (usize, usize),
}

struct SuspiciousTableRemoveVisitor<'ast> {
    matches: Vec<SuspiciousTableRemove>,
    scope_manager: &'ast ScopeManager,
}

impl SuspiciousTableRemoveVisitor<'_> {
    /// Returns the arguments if this is exactly `table.<name>(...)`, using the global `table`.
    fn table_call_arguments<'a>(
        &self,
        call: &'a ast::FunctionCall,
        name: &str,
    ) -> Option<Vec<&'a ast::Expression>> {
        let mut suffixes = call.suffixes();

        if_chain::if_chain! {
            if name_path_from_prefix_suffix(call.prefix(), call.suffixes())? == ["table", name];
            if let Some(ast::Suffix::Index(_)) = suffixes.next();
            if let Some(ast::Suffix::Call(ast::Call::AnonymousCall(arguments))) = suffixes.next();
            if suffixes.next().is_none();
            if let ast::FunctionArgs::Parentheses { arguments, .. } = &**arguments;
            if !self
                .scope_manager
                .reference_at_byte(call.start_position()?.bytes())
                .is_some_and(|reference| reference.resolved.is_some());
            then {
                Some(arguments.iter().collect())
            } else {
                None
            }
        }
    }
}

impl Visitor for SuspiciousTableRemoveVisitor<'_> {
    fn visit_function_call(&mut self, call: &ast::FunctionCall) {
        if_chain::if_chain! {
            if let Some(arguments) = self.table_call_arguments(call, "remove");
            if let [_, position] = arguments[..];
            if let ast::Expression::FunctionCall(find_call) = strip_parentheses(position);
            if self.table_call_arguments(find_call, "find").is_some();
            then {
                self.matches.push(SuspiciousTableRemove {
                    range: range(call),
                    find_range: range(find_call),
                });
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{super::test_util::*, *};
    use crate::StandardLibrary;

    #[test]
    fn test_suspicious_table_remove() {
        test_lint_config(
            SuspiciousTableRemoveLint::new(()).unwrap(),
            "suspicious_table_remove",
            "suspicious_table_remove",
            TestUtilConfig {
                standard_library: StandardLibrary::from_name("luau").unwrap(),
                ..Default::default()
            },
        );
    }

    #[test]
    fn test_no_table_find() {
        test_lint_config_with_output(
            SuspiciousTableRemoveLint::new(()).unwrap(),
            "suspicious_table_remove",
            "suspicious_table_remove",
            TestUtilConfig::default(),
            "no_table_find.stderr",
        );
    }
}
