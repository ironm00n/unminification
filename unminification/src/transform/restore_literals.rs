
use swc_core::{
	common::DUMMY_SP,
	ecma::{ast::*, atoms::js_word},
};

use crate::TransformVisitor;


impl TransformVisitor {
	/// - `!0` ➞ `true`
	/// - `!1` ➞ `false`
	pub fn restore_booleans(&mut self, expr: &mut Expr) {
		match expr {
			Expr::Unary(UnaryExpr {
				op: op!("!"),
				arg: box Expr::Lit(Lit::Num(Number { value: ref num_val, .. })),
				..
			}) if *num_val == 0.0 || *num_val == 1.0 => {
				*expr = Expr::Lit(Lit::Bool(Bool {
					span: DUMMY_SP,
					value: num_val == &0.0,
				}));
			}
			_ => {}
		}
	}

	/// - `void 0` ➞ `undefined`
	pub fn restore_undefined(&mut self, expr: &mut Expr) {
		match expr {
			Expr::Unary(UnaryExpr {
				op: op!("void"),
				arg: box Expr::Lit(Lit::Num(Number { value: ref num_val, .. })),
				..
			}) if *num_val == 0.0 => {
				*expr = Expr::Ident(Ident::new(js_word!("undefined"), DUMMY_SP));
			}
			_ => {}
		}
	}

	/// - `1/0` ➞ `Infinity`
	/// - `-1/0` ➞ `-Infinity`
	pub fn restore_infinity(&mut self, expr: &mut Expr) {
		match expr {
			Expr::Bin(binary @ BinExpr { op: op!("/"), .. }) => {
				let mut negative = false;

				let num_left = match &*binary.left {
					Expr::Lit(Lit::Num(num_lit)) => num_lit,
					Expr::Unary(UnaryExpr {
						op: op!(unary, "-"),
						arg: box Expr::Lit(Lit::Num(num_lit)),
						..
					}) => {
						negative = true;
						num_lit
					}
					_ => return,
				};

				let num_right = match binary.right.as_lit() {
					Some(Lit::Num(num_lit)) => num_lit,
					_ => return,
				};

				if num_left.value == 1.0 && num_right.value == 0.0 {
					let infinity = Expr::Ident(Ident::new(js_word!("Infinity"), DUMMY_SP));

					if negative {
						*expr = Expr::Unary(UnaryExpr {
							span: DUMMY_SP,
							op: op!(unary, "-"),
							arg: Box::new(infinity),
						})
					} else {
						*expr = infinity;
					}
				}
			}
			_ => {}
		}
	}
}
