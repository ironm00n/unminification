use crate::TransformVisitor;
use swc_core::{
	common::DUMMY_SP,
	ecma::{ast::*, utils::member_expr},
};

const JS_MAX_SAFE_INTEGER: f64 = 9007199254740991.0;

impl TransformVisitor {
	pub fn restore_max_safe_integer(&mut self, expr: &mut Expr) {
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
}
