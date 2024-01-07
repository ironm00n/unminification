use crate::{opt_paren, opt_parens, TransformVisitor};
use swc_core::{
	common::DUMMY_SP,
	ecma::{ast::*, visit::VisitMut},
};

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
		Stmt::Expr(ExprStmt {
			expr: opt_parens!(box Expr::Seq(..)),
			..
		}) | Stmt::Expr(ExprStmt {
			expr: opt_parens!(
				box Expr::Assign(AssignExpr {
					right: opt_parens!(box Expr::Seq(..)),
					..
				})
			),
			..
		}) | Stmt::Return(ReturnStmt {
			arg: Some(opt_parens!(box Expr::Seq(..))),
			..
		}) | Stmt::Throw(ThrowStmt {
			arg: opt_parens!(box Expr::Seq(..)),
			..
		}) | Stmt::If(IfStmt {
			test: opt_parens!(box Expr::Seq(..)),
			..
		}) | Stmt::Switch(SwitchStmt {
			discriminant: opt_parens!(box Expr::Seq(..)),
			..
		}) | Stmt::ForIn(ForInStmt {
			right: opt_parens!(box Expr::Seq(..)),
			..
		}) | Stmt::ForOf(ForOfStmt {
			right: opt_parens!(box Expr::Seq(..)),
			..
		})
	};
}

/// Replaces sequences with normal statements in the following forms:
/// - `foo(), bar();` ➞ `foo(); bar();`
/// - `foo = (baz(), bar);` ➞ `baz(); foo = bar`
/// - `return (foo(), bar)` ➞ `foo(); return bar;`
/// - `throw (foo(), bar)` ➞ `foo(); throw bar;`
/// - `if ((foo = bar, baz)) ...` ➞ `foo = bar; if (baz) ...`
/// - `switch (foo(), bar) {}` ➞ `foo(); switch(bar) {}`
/// - `for (foo in (baz(), bar)) ...` ➞ `baz(); for (foo in bar) ...`
/// - `for (foo of (baz(), bar)) ...` ➞ `baz(); for (foo of bar) ...`
/// 
/// note: it is not valid to desequence while, do...while, and for loop tests or
/// for loop updates
fn desequence_stmt(stmt: &mut Stmt, stmts: &mut Vec<Stmt>) {
	match stmt {
		// `foo(), bar();` ➞ `foo(); bar();`
		Stmt::Expr(ExprStmt {
			expr: opt_parens!(box Expr::Seq(SeqExpr { exprs: seq_exprs, .. })),
			..
		}) => {
			for expr in seq_exprs {
				stmts.push(Stmt::Expr(ExprStmt { span: DUMMY_SP, expr: expr.clone() }));
			}
		}

		// `foo = (baz(), bar);` ➞ `baz(); foo = bar`
		Stmt::Expr(ExprStmt {
			expr: opt_parens!(
				box Expr::Assign(AssignExpr {
					op,
					left,
					right: opt_parens!(box Expr::Seq(SeqExpr { exprs, .. })),
					..
				})
			),
			..
		}) => {
			desequence_many!(exprs, stmts, |expr: Box<Expr>| expr_stmt!(Expr::Assign(AssignExpr {
				op: op.clone(),
				left: left.clone(),
				right: expr.clone(),
				span: DUMMY_SP,
			})));
		}

		// `return (foo(), bar)` ➞ `foo(); return bar;`
		Stmt::Return(ReturnStmt {
			arg: Some(opt_paren!(box Expr::Seq(SeqExpr { exprs, .. }))),
			..
		}) => {
			desequence_many!(exprs, stmts, |expr: Box<Expr>| Stmt::Return(ReturnStmt {
				arg: Some(expr.clone()),
				span: DUMMY_SP,
			}));
		}

		// `throw (foo(), bar)` ➞ `foo(); throw bar;`
		Stmt::Throw(ThrowStmt {
			arg: opt_parens!(box Expr::Seq(SeqExpr { exprs, .. })),
			..
		}) => {
			desequence_many!(exprs, stmts, |expr: Box<Expr>| Stmt::Throw(ThrowStmt { arg: expr.clone(), span: DUMMY_SP }));
		}

		// `if ((foo = bar, baz)) ...` ➞ `foo = bar; if (baz) ...`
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

		// `switch (foo(), bar) {}` ➞ `foo(); switch(bar) {}`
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

		// `for (foo in (baz(), bar)) ...` ➞ `baz(); for (foo in bar) ...`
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

		// `for (foo of (baz(), bar)) ...` ➞ `baz(); for (foo of bar) ...`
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

		_ => stmts.push(stmt.clone()),
	}
}

macro_rules! block_stmt {
	($stmt:ident) => {
		Box::new(block_stmt!($stmt, nobox))
	};

	($stmt:ident, nobox) => {
		Stmt::Block(BlockStmt {
			stmts: vec![$stmt.clone()],
			span: DUMMY_SP,
		})
	};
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

				_ => stmts_updated.push(stmt),
			}
		}

		for mut stmt in stmts_updated.iter_mut() {
			self.visit_mut_stmt(&mut stmt);
		}

		*stmts = stmts_updated;
	}

	pub fn make_blocks(&mut self, stmt: &mut Stmt) {
		match stmt {
			Stmt::If(IfStmt {
				test,
				cons: box cons_inner_stmt @ stmt_match!(),
				alt: Some(box alt_inner_stmt @ stmt_match!()),
				..
			}) => {
				*stmt = Stmt::If(IfStmt {
					test: test.clone(),
					cons: block_stmt!(cons_inner_stmt),
					alt: Some(block_stmt!(alt_inner_stmt)),
					span: DUMMY_SP,
				})
			}

			Stmt::If(IfStmt {
				test,
				cons: box inner_stmt @ stmt_match!(),
				alt,
				..
			}) => {
				*stmt = Stmt::If(IfStmt {
					test: test.clone(),
					cons: block_stmt!(inner_stmt),
					alt: alt.clone(),
					span: DUMMY_SP,
				})
			}

			Stmt::If(IfStmt {
				test,
				cons,
				alt: Some(box inner_stmt @ stmt_match!()),
				..
			}) => {
				*stmt = Stmt::If(IfStmt {
					test: test.clone(),
					cons: cons.clone(),
					alt: Some(block_stmt!(inner_stmt)),
					span: DUMMY_SP,
				})
			}

			Stmt::For(ForStmt {
				test,
				body: box inner_stmt @ stmt_match!(),
				init,
				update,
				..
			}) => {
				*stmt = Stmt::For(ForStmt {
					test: test.clone(),
					body: block_stmt!(inner_stmt),
					init: init.clone(),
					update: update.clone(),
					span: DUMMY_SP,
				})
			}

			Stmt::ForIn(ForInStmt {
				left,
				right,
				body: box inner_stmt @ stmt_match!(),
				..
			}) => {
				*stmt = Stmt::ForIn(ForInStmt {
					left: left.clone(),
					right: right.clone(),
					body: block_stmt!(inner_stmt),
					span: DUMMY_SP,
				})
			}

			Stmt::ForOf(ForOfStmt {
				left,
				right,
				body: box inner_stmt @ stmt_match!(),
				is_await,
				..
			}) => {
				*stmt = Stmt::ForOf(ForOfStmt {
					left: left.clone(),
					right: right.clone(),
					body: block_stmt!(inner_stmt),
					is_await: *is_await,
					span: DUMMY_SP,
				})
			}

			Stmt::While(WhileStmt {
				test,
				body: box inner_stmt @ stmt_match!(),
				..
			}) => {
				*stmt = Stmt::While(WhileStmt {
					test: test.clone(),
					body: block_stmt!(inner_stmt),
					span: DUMMY_SP,
				})
			}

			Stmt::DoWhile(DoWhileStmt {
				body: box inner_stmt @ stmt_match!(),
				test,
				..
			}) => {
				*stmt = Stmt::DoWhile(DoWhileStmt {
					body: block_stmt!(inner_stmt),
					test: test.clone(),
					span: DUMMY_SP,
				})
			}

			_ => {}
		}
	}

	pub fn make_fn_block(&mut self, expr: &mut Expr) {
		match expr {
			Expr::Arrow(ArrowExpr {
				params,
				body: box BlockStmtOrExpr::Expr(opt_parens!(box Expr::Seq(SeqExpr { exprs, .. }))),
				is_async,
				is_generator,
				type_params,
				return_type,
				..
			}) => {
				let mut new_stmts = Vec::with_capacity(exprs.len());

				desequence_many!(exprs, new_stmts, |expr: Box<Expr>| Stmt::Return(ReturnStmt {
					arg: Some(expr.clone()),
					span: DUMMY_SP,
				}));

				*expr = Expr::Arrow(ArrowExpr {
					params: params.clone(),
					body: Box::new(BlockStmtOrExpr::BlockStmt(BlockStmt { stmts: new_stmts, span: DUMMY_SP })),
					is_async: *is_async,
					is_generator: *is_generator,
					type_params: type_params.clone(),
					return_type: return_type.clone(),
					span: DUMMY_SP,
				})
			}
			_ => {}
		}
	}
}
