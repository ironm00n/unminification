use swc_core::{common::DUMMY_SP, ecma::ast::*};

use crate::{opt_parens, TransformVisitor};

impl TransformVisitor {
	pub fn restore_if(&mut self, stmt: &mut Stmt) {
		match stmt {
			// foo && (a, b, c); -> if (foo) {a; b; c;};
			Stmt::Expr(ExprStmt {
				expr: box Expr::Bin(BinExpr {
					op: op!("&&"),
					left,
					right: opt_parens!(seq @ box Expr::Seq(..)),
					..
				}),
				..
			}) => {
				*stmt = Stmt::If(IfStmt {
					test: left.clone(),
					cons: Box::new(Stmt::Block(BlockStmt {
						stmts: vec![Stmt::Expr(ExprStmt { expr: seq.clone(), span: DUMMY_SP })], // desequence handles this
						span: DUMMY_SP,
					})),
					alt: None,
					span: DUMMY_SP,
				})
			}

			// foo && bar; -> if (foo) bar;
			Stmt::Expr(ExprStmt {
				expr: box Expr::Bin(BinExpr { op: op!("&&"), left, right, .. }),
				..
			}) => {
				*stmt = Stmt::If(IfStmt {
					test: left.clone(),
					cons: Box::new(Stmt::Expr(ExprStmt { expr: right.clone(), span: DUMMY_SP })),
					alt: None,
					span: DUMMY_SP,
				})
			}

			_ => {}
		}
	}
}
