use swc_core::{
	common::DUMMY_SP,
	ecma::{ast::*, visit::VisitMut},
};

use crate::{opt_paren, opt_parens, TransformVisitor};

macro_rules! desequence_many {
	($exprs:expr, $stmts:ident, $wrap:expr) => {
		for (i, expr) in $exprs.iter().enumerate() {
			if i < $exprs.len() - 1 {
				$stmts.push(Stmt::Expr(ExprStmt { expr: expr.clone(), span: DUMMY_SP }));
			} else {
				$stmts.push($wrap(expr.clone()));
			}
		}
	};
}

macro_rules! expr_stmt {
	($expr:expr) => {
		Stmt::Expr(ExprStmt {
			expr: Box::new($expr),
			span: DUMMY_SP,
		})
	};
}

macro_rules! stmt_match {
	() => {
		Stmt::Expr(ExprStmt { expr: box Expr::Seq(..), .. })
		| Stmt::Expr(ExprStmt { expr: box Expr::Assign(AssignExpr { right: opt_parens!(box Expr::Seq(..)), .. }), .. })
		| Stmt::ForIn(ForInStmt { right: opt_parens!(box Expr::Seq(..)), .. })
		| Stmt::Return(ReturnStmt { arg: Some(opt_parens!(box Expr::Seq(..))), .. })
		| Stmt::If(IfStmt { test: opt_parens!(box Expr::Seq(..)), .. })
		| Stmt::Switch(SwitchStmt { discriminant: opt_parens!(box Expr::Seq(..)), .. })
		| Stmt::Throw(ThrowStmt { arg: opt_parens!(box Expr::Seq(..)), .. })
	};
}

fn desequence_stmt(stmt: &mut Stmt, stmts: &mut Vec<Stmt>) {
	match stmt {
		// converts a sequence of expressions into normal statements
		Stmt::Expr(ExprStmt {
			expr: opt_parens!(box Expr::Seq(SeqExpr { exprs: seq_exprs, .. })),
			..
		}) => {
			for expr in seq_exprs {
				stmts.push(Stmt::Expr(ExprStmt { span: DUMMY_SP, expr: expr.clone() }));
			}
		}

		// assignment statement with sequence expressions
		Stmt::Expr(ExprStmt {
			expr: box Expr::Assign(AssignExpr {
				op,
				left,
				right: opt_parens!(box Expr::Seq(SeqExpr { exprs, .. })),
				..
			}),
			..
		}) => {
			desequence_many!(exprs, stmts, |expr: Box<Expr>| expr_stmt!(Expr::Assign(AssignExpr {
				op: op.clone(),
				left: left.clone(),
				right: expr.clone(),
				span: DUMMY_SP,
			})));
		}

		// moves all but the last expression in the right side of a for in loop
		Stmt::ForIn(ForInStmt {
			left,
			right: opt_parens!(box Expr::Seq(SeqExpr { exprs, .. })),
			body,
			..
		}) => {
			desequence_many!(exprs, stmts, |expr: Box<Expr>| Stmt::ForIn(ForInStmt {
				left: left.clone(),
				right: expr.clone(),
				body: body.clone(),
				span: DUMMY_SP,
			}));
		}

		// moves all but the last expression in the right side of a for of loop
		Stmt::ForOf(ForOfStmt {
			left,
			right: opt_parens!(box Expr::Seq(SeqExpr { exprs, .. })),
			body,
			is_await,
			..
		}) => {
			desequence_many!(exprs, stmts, |expr: Box<Expr>| Stmt::ForOf(ForOfStmt {
				left: left.clone(),
				right: expr.clone(),
				body: body.clone(),
				is_await: is_await.clone(),
				span: DUMMY_SP,
			}));
		}

		// removes all but the last element in a sequence from a return statement
		// and converts the into normal statements
		Stmt::Return(ReturnStmt {
			arg: Some(opt_paren!(box Expr::Seq(SeqExpr { exprs, .. }))),
			..
		}) => {
			desequence_many!(exprs, stmts, |expr: Box<Expr>| Stmt::Return(ReturnStmt {
				arg: Some(expr.clone()),
				span: DUMMY_SP,
			}));
		}

		// removes all but the last element in a sequence from an if statement
		// and converts the into normal statements
		Stmt::If(IfStmt {
			test: opt_parens!(box Expr::Seq(SeqExpr { exprs, .. })),
			cons,
			alt,
			..
		}) => {
			desequence_many!(exprs, stmts, |expr: Box<Expr>| Stmt::If(IfStmt {
				test: expr.clone(),
				cons: cons.clone(),
				alt: alt.clone(),
				span: DUMMY_SP,
			}));
		}

		// removes all but the last element in a sequence from a switch statement
		// and converts the into normal statements
		Stmt::Switch(SwitchStmt {
			discriminant: opt_parens!(box Expr::Seq(SeqExpr { exprs, .. })),
			cases,
			..
		}) => {
			desequence_many!(exprs, stmts, |expr: Box<Expr>| Stmt::Switch(SwitchStmt {
				discriminant: expr.clone(),
				cases: cases.clone(),
				span: DUMMY_SP,
			}));
		}

		// removes all but the last element in a sequence from a throw statement
		// and converts the into normal statements
		Stmt::Throw(ThrowStmt {
			arg: opt_parens!(box Expr::Seq(SeqExpr { exprs, .. })),
			..
		}) => {
			desequence_many!(exprs, stmts, |expr: Box<Expr>| Stmt::Throw(ThrowStmt { arg: expr.clone(), span: DUMMY_SP }));
		}

		_ => stmts.push(stmt.clone()),
	}
}

macro_rules! reapply_stmt {
	($self:ident, $stmt:expr) => {{
		let mut new_stmt = $stmt;
		$self.visit_mut_stmt(&mut new_stmt);
		new_stmt
	}};
	($self:ident, $stmt:expr, opt) => {{
		let mut new_stmt = $stmt;
		$self.visit_mut_stmt(&mut new_stmt);
		Some(new_stmt)
	}};
}

impl TransformVisitor {
	pub fn desequence_stmts(&mut self, stmts: &mut Vec<Stmt>) {
		let mut stmts_updated = Vec::with_capacity(stmts.len());

		for mut stmt in stmts.drain(..) {
			match stmt {
				// converts a sequence of expressions into normal statements
				stmt_match!() => {
					desequence_stmt(&mut stmt, &mut stmts_updated);
				}

				Stmt::If(IfStmt {
					test,
					cons: mut cons_inner_stmt @ box (stmt_match!()),
					alt: Some(mut alt_inner_stmt @ box (stmt_match!())),
					..
				}) => {
					let mut if_stmts = Vec::new();
					let mut else_stmts = Vec::new();

					desequence_stmt(&mut cons_inner_stmt, &mut if_stmts);
					desequence_stmt(&mut alt_inner_stmt, &mut else_stmts);

					stmts_updated.push(Stmt::If(IfStmt {
						test,
						cons: reapply_stmt!(self, Box::new(Stmt::Block(BlockStmt { stmts: if_stmts, span: DUMMY_SP }))),
						alt: reapply_stmt!(self, Box::new(Stmt::Block(BlockStmt { stmts: else_stmts, span: DUMMY_SP })), opt),
						span: DUMMY_SP,
					}))
				}

				Stmt::If(IfStmt {
					test,
					cons: mut inner_stmt @ box (stmt_match!()),
					alt,
					..
				}) => {
					let mut if_stmts = Vec::new();

					desequence_stmt(&mut inner_stmt, &mut if_stmts);

					stmts_updated.push(Stmt::If(IfStmt {
						test,
						cons: reapply_stmt!(self, Box::new(Stmt::Block(BlockStmt { stmts: if_stmts, span: DUMMY_SP }))),
						alt,
						span: DUMMY_SP,
					}))
				}

				Stmt::If(IfStmt {
					test,
					cons,
					alt: Some(mut inner_stmt @ box (stmt_match!())),
					..
				}) => {
					let mut else_stmts = Vec::new();

					desequence_stmt(&mut inner_stmt, &mut else_stmts);

					stmts_updated.push(Stmt::If(IfStmt {
						test,
						cons,
						alt: reapply_stmt!(self, Box::new(Stmt::Block(BlockStmt { stmts: else_stmts, span: DUMMY_SP })), opt),
						span: DUMMY_SP,
					}))
				}

				Stmt::For(ForStmt {
					test,
					body: mut inner_stmt @ box (stmt_match!()),
					init,
					update,
					..
				}) => {
					let mut for_stmts = Vec::new();

					desequence_stmt(&mut inner_stmt, &mut for_stmts);

					stmts_updated.push(Stmt::For(ForStmt {
						test,
						body: reapply_stmt!(self, Box::new(Stmt::Block(BlockStmt { span: DUMMY_SP, stmts: for_stmts }))),
						init,
						update,
						span: DUMMY_SP,
					}))
				}

				Stmt::While(WhileStmt {
					test,
					body: mut inner_stmt @ box (stmt_match!()),
					..
				}) => {
					let mut while_stmts = Vec::new();

					desequence_stmt(&mut inner_stmt, &mut while_stmts);

					stmts_updated.push(Stmt::While(WhileStmt {
						test,
						body: reapply_stmt!(self, Box::new(Stmt::Block(BlockStmt { span: DUMMY_SP, stmts: while_stmts }))),
						span: DUMMY_SP,
					}))
				}

				_ => stmts_updated.push(stmt),
			}
		}

		for mut stmt in stmts_updated.iter_mut() {
			self.visit_mut_stmt(&mut stmt);
		}

		*stmts = stmts_updated;
	}
}
