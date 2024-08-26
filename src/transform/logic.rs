use crate::{equality_ops, opt_parens, relational_ops, transform_test, utils::is_effective_literal, TransformVisitor};
use swc_core::{common::DUMMY_SP, ecma::ast::*};

/// puts the stmt in a block stmt if it is a sequence expr
macro_rules! block_if_needed {
	($orig:ident) => {
		match $orig {
			opt_parens!(seq @ box Expr::Seq(..)) => {
				Box::new(Stmt::Block(BlockStmt {
					stmts: vec![Stmt::Expr(ExprStmt { expr: seq.clone(), span: DUMMY_SP })], // desequence handles this
					span: DUMMY_SP,
				}))
			},

			_ => Box::new(Stmt::Expr(ExprStmt { expr: $orig.clone(), span: DUMMY_SP }))
		}
	};
}

/// Negates the expression
pub(crate) fn negate(expr: &Box<Expr>) -> Box<Expr> {
	match expr {
		box Expr::Paren(ParenExpr { expr: inner, .. }) => Box::new(Expr::Paren(ParenExpr {
			expr: negate(&inner),
			span: DUMMY_SP,
		})),

		box Expr::Unary(UnaryExpr { op: op!("!"), arg, .. }) => match arg {
			// remove redundant parenthesis
			opt_parens!(box Expr::Paren(ParenExpr { expr, .. })) => expr.clone(),
			_ => arg.clone(),
		},

		box Expr::Bin(BinExpr {
			op: op @ (equality_ops!() | relational_ops!()),
			left,
			right,
			..
		}) => Box::new(Expr::Bin(BinExpr {
			op: match op {
				op!("==") => op!("!="),
				op!("!=") => op!("=="),
				op!("===") => op!("!=="),
				op!("!==") => op!("==="),

				op!(">") => op!("<="),
				op!(">=") => op!("<"),
				op!("<") => op!(">="),
				op!("<=") => op!(">"),

				_ => unreachable!(),
			},
			left: left.clone(),
			right: right.clone(),
			span: DUMMY_SP,
		})),

		box Expr::Bin(BinExpr {
			op: op @ (op!("&&") | op!("||")),
			left,
			right,
			..
		}) => Box::new(Expr::Bin(BinExpr {
			op: match op {
				op!("&&") => op!("||"),
				op!("||") => op!("&&"),
				_ => unreachable!(),
			},
			left: negate(&left),
			right: negate(&right),
			span: DUMMY_SP,
		})),

		_ => Box::new(Expr::Unary(UnaryExpr {
			op: op!("!"),
			arg: expr.clone(),
			span: DUMMY_SP,
		})),
	}
}

impl TransformVisitor {
	/// - `foo && (a, b, c);` ➞ `if (foo) {a; b; c;};`
	/// - `foo && bar;` 			➞ `if (foo) bar;`
	/// - `foo || (a, b, c);` ➞ `if (!foo) {a; b; c;};`
	/// - `foo || bar;` 			➞ `if (!foo) bar;`
	pub fn restore_if(&mut self, stmt: &mut Stmt) {
		match stmt {
			Stmt::Expr(ExprStmt {
				expr: opt_parens!(box Expr::Bin(BinExpr { op: op!("&&"), left, right, .. })),
				..
			}) => {
				*stmt = Stmt::If(IfStmt {
					test: left.clone(),
					cons: block_if_needed!(right),
					alt: None,
					span: DUMMY_SP,
				})
			}

			Stmt::Expr(ExprStmt {
				expr: opt_parens!(box Expr::Bin(BinExpr { op: op!("||"), left, right, .. })),
				..
			}) => {
				*stmt = Stmt::If(IfStmt {
					test: negate(left),
					cons: block_if_needed!(right),
					alt: None,
					span: DUMMY_SP,
				})
			}

			_ => {}
		}
	}

	/// - `foo ? (a, b) : (c, d);`	➞ `if (foo) { a; b; }; else { c; d; };`
	/// - `foo ? (a, b) : c;`				➞ `if (foo) { a; b; }; else c;`
	/// - `foo ? a : (c, d);`				➞ `if (foo) a; else { c; d; };`
	/// - `foo ? a : c;`  					➞ `if (foo) a; else c;`
	pub fn convert_ternary_statement(&mut self, stmt: &mut Stmt) {
		match stmt {
			Stmt::Expr(ExprStmt {
				expr: opt_parens!(box Expr::Cond(CondExpr { test, cons, alt, .. })),
				..
			}) => {
				*stmt = Stmt::If(IfStmt {
					test: test.clone(),
					cons: block_if_needed!(cons),
					alt: Some(block_if_needed!(alt)),
					span: DUMMY_SP,
				})
			}
			_ => {}
		}
	}

	/// swc switches the order of binary expressions so that constants are on the
	/// left rather than the right
	pub fn restore_bin_constants(&mut self, expr: &mut Expr) {
		match expr {
			Expr::Bin(BinExpr {
				left,
				op: op @ (equality_ops!() | relational_ops!()),
				right,
				..
			}) if is_effective_literal(&left) => {
				*expr = Expr::Bin(BinExpr {
					left: right.clone(),
					op: match op {
						equality_ops!() => *op,

						op!(">") => op!("<"),
						op!(">=") => op!("<="),
						op!("<") => op!(">"),
						op!("<=") => op!(">="),

						_ => unreachable!(),
					},
					right: left.clone(),
					span: DUMMY_SP,
				})
			}
			_ => {}
		}
	}

	/// - `typeof foo > "u"` ➞ `typeof foo === "undefined"`
	/// - `typeof foo < "u"` ➞ `typeof foo !== "undefined"`
	pub fn restore_typeof_undefined(&mut self, expr: &mut Expr) {
		match expr {
			Expr::Bin(BinExpr {
				op: op @ (op!(">") | op!("<")),
				left: left @ box Expr::Unary(UnaryExpr { op: op!("typeof"), .. }),
				right: box Expr::Lit(Lit::Str(Str { value, .. })),
				..
			}) if &**value == "u" => {
				*expr = Expr::Bin(BinExpr {
					op: match op {
						op!(">") => op!("==="),
						op!("<") => op!("!=="),
						_ => unreachable!(),
					},
					left: left.clone(),
					right: "undefined".into(),
					span: DUMMY_SP,
				})
			}

			_ => {}
		}
	}
}

transform_test!(
	negate_test,
	r#"(1 === e[0] && 0 === e[1] && 0 === e[2] && 1 === e[3] && 0 === e[4] && 0 === e[5]) ||
			((this.cache = null), this.queue.push(e));"#,
	r#"if (e[0] !== 1 || e[1] !== 0 || e[2] !== 0 || e[3] !== 1 || e[4] !== 0 || e[5] !== 0) {
		this.cache = null;
		this.queue.push(e);
	}"#
);
