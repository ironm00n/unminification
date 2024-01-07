use crate::TransformVisitor;
use swc_core::{
	common::DUMMY_SP,
	ecma::{ast::*, utils::member_expr},
};

const JS_MAX_SAFE_INTEGER: f64 = 9007199254740991.0;

impl TransformVisitor {
	/// - `9007199254740991` ➞ `Number.MAX_SAFE_INTEGER`
	/// - `-9007199254740991` ➞ `Number.MIN_SAFE_INTEGER`
	pub fn restore_safe_integer(&mut self, expr: &mut Expr) {
		match expr {
			Expr::Unary(UnaryExpr {
				op: op!(unary, "-"),
				arg: box Expr::Lit(Lit::Num(Number { value, .. })),
				..
			}) if *value == JS_MAX_SAFE_INTEGER => {
				*expr = Box::into_inner(member_expr!(DUMMY_SP, Number.MIN_SAFE_INTEGER));
			}

			Expr::Lit(Lit::Num(Number { value, .. })) if *value == JS_MAX_SAFE_INTEGER => {
				*expr = Box::into_inner(member_expr!(DUMMY_SP, Number.MAX_SAFE_INTEGER));
			}

			_ => {}
		}
	}

	/// - `for (;;) ...` ➞ `while (true) ...`
	/// - `for (; cond;) ...` ➞ `while (cond) ...`
	pub fn convert_while_loop(&mut self, stmt: &mut Stmt) {
		match stmt {
			Stmt::For(ForStmt {
				init: None,
				test: None,
				update: None,
				body,
				..
			}) => {
				*stmt = Stmt::While(WhileStmt {
					test: Box::new(Expr::Lit(Lit::Bool(Bool { value: true, span: DUMMY_SP }))),
					body: body.clone(),
					span: DUMMY_SP
				})
			}

			Stmt::For(ForStmt {
				init: None,
				test: Some(test),
				update: None,
				body,
				..
			}) => {
				*stmt = Stmt::While(WhileStmt {
					test: test.clone(),
					body: body.clone(),
					span: DUMMY_SP
				})
			}
			
			_ => {}
		}
	}
}
