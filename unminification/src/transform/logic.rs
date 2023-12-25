use swc_core::{common::DUMMY_SP, ecma::ast::*};

use crate::{opt_parens, TransformVisitor};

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

impl TransformVisitor {
	pub fn restore_if(&mut self, stmt: &mut Stmt) {
		match stmt {
			// foo && (a, b, c); ➞ if (foo) {a; b; c;};
			// foo && bar; ➞ if (foo) bar;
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

			_ => {}
		}
	}

	pub fn convert_ternary_statement(&mut self, stmt: &mut Stmt) {
		match stmt {
			// foo ? (a, b) : (c, d); ➞ if (foo) { a; b; }; else { c; d; };
			// foo ? (a, b) : c;  		➞ if (foo) { a; b; }; else c;
			// foo ? a : (c, d);  		➞ if (foo) a; else { c; d; };
			// foo ? a : c;  					➞ if (foo) a; else c;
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
}
