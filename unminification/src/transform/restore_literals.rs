use swc_core::{
	common::DUMMY_SP,
	ecma::{ast::*, atoms::js_word},
};

use crate::{transform_test, TransformVisitor};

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
					value: *num_val == 0.0,
					span: DUMMY_SP,
				}));
			}
			_ => {}
		}
	}

	/// `void 0` ➞ `undefined`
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

	/// -  `1/0` ➞ `Infinity`
	/// - `-1/0` ➞ `-Infinity`
	pub fn restore_infinity(&mut self, expr: &mut Expr) {
		match expr {
			Expr::Bin(BinExpr {
				left: box left @ (Expr::Lit(..) | Expr::Unary(..)),
				op: op!("/"),
				right: box Expr::Lit(Lit::Num(Number { value: num_right, .. })),
				..
			}) => {
				let (num_left, negative) = match *left {
					Expr::Lit(Lit::Num(Number { value: num_val, .. })) => (num_val, false),
					Expr::Unary(UnaryExpr {
						op: op!(unary, "-"),
						arg: box Expr::Lit(Lit::Num(Number { value: num_val, .. })),
						..
					}) => (num_val, true),
					_ => return,
				};

				if num_left == 1.0 && *num_right == 0.0 {
					let infinity = Expr::Ident(Ident::new(js_word!("Infinity"), DUMMY_SP));

					*expr = if negative {
						Expr::Unary(UnaryExpr {
							op: op!(unary, "-"),
							arg: Box::new(infinity),
							span: DUMMY_SP,
						})
					} else {
						infinity
					};
				}
			}
			_ => {}
		}
	}

	/// `0 / 0` ➞ `NaN`
	pub fn restore_nan(&mut self, expr: &mut Expr) {
		match expr {
			Expr::Bin(BinExpr {
				left: box Expr::Lit(Lit::Num(Number { value: num_left, .. })),
				op: op!("/"),
				right: box Expr::Lit(Lit::Num(Number { value: num_right, .. })),
				..
			}) if *num_left == 0.0 && *num_right == 0.0 => {
				*expr = Expr::Ident(Ident {
					sym: js_word!("NaN"),
					span: DUMMY_SP,
					optional: false,
				})
			}
			_ => {}
		}
	}
}

transform_test!(
	restore_true,
	r#"!0;"#,   // input
	r#"true;"#  // output
);

transform_test!(
	restore_false,
	r#"!1;"#,    // input
	r#"false;"#  // output
);

transform_test!(
	restore_undefined,
	r#"void 0;"#,    // input
	r#"undefined;"#  // output
);

transform_test!(
	restore_infinity,
	r#"1 / 0; -1 / 0;"#,       // input
	r#"Infinity; -Infinity;"#  // output
);

transform_test!(
	restore_nan,
	r#"0 / 0;"#, // input
	r#"NaN"#     // output
);
