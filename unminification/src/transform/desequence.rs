use crate::{opt_paren, opt_parens, /* transform_test, */ TransformVisitor};
use swc_core::{
	common::DUMMY_SP,
	ecma::{
		ast::*,
		visit::{noop_visit_type, Visit, VisitMut, VisitWith},
	},
};

macro_rules! add_expr_stmt {
	($stmts:ident, $expr:expr) => {
		$stmts.push(Stmt::Expr(ExprStmt { expr: $expr.clone(), span: DUMMY_SP }))
	};
}

macro_rules! desequence_many {
	($exprs:expr, $stmts:ident, $wrap:expr) => {
		for (i, expr) in $exprs.iter().enumerate() {
			if i < $exprs.len() - 1 {
				add_expr_stmt!($stmts, expr);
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
		}) /* | Stmt::For(ForStmt {
			init: Some(VarDeclOrExpr::Expr(opt_parens!(box Expr::Seq(..)))),
			..
		}) */ | Stmt::ForIn(ForInStmt {
			right: opt_parens!(box Expr::Seq(..)),
			..
		}) | Stmt::ForOf(ForOfStmt {
			right: opt_parens!(box Expr::Seq(..)),
			..
		})
	};
}

struct VariableUseFinder {
	look: Id,
	found: bool,
}

impl Visit for VariableUseFinder {
	noop_visit_type!();

	fn visit_ident(&mut self, ident: &Ident) {
		if ident.to_id() == self.look {
			self.found = true;
		} else {
			ident.visit_children_with(self);
		}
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
	/// Replaces sequences with normal statements in the following forms:
	/// - `foo(), bar();` ➞ `foo(); bar();`
	/// - `foo = (baz(), bar);` ➞ `baz(); foo = bar`
	/// - `return (foo(), bar)` ➞ `foo(); return bar;`
	/// - `throw (foo(), bar)` ➞ `foo(); throw bar;`
	/// - `if ((foo = bar, baz)) ...` ➞ `foo = bar; if (baz) ...`
	/// - `switch (foo(), bar) {}` ➞ `foo(); switch(bar) {}`
	/// - `for (foo(), bar = 0; bar > 10; bar++) ...` ➞ `foo(); for (bar = 0; bar > 10; bar++) ...`
	/// - `for (foo in (baz(), bar)) ...` ➞ `baz(); for (foo in bar) ...`
	/// - `for (foo of (baz(), bar)) ...` ➞ `baz(); for (foo of bar) ...`
	///
	/// note: it is not valid to desequence while, do...while, and for loop tests or
	/// for loop updates
	fn desequence_stmt(&mut self, stmt: &mut Stmt, stmts: &mut Vec<Stmt>) {
		match stmt {
			// `foo(), bar();` ➞ `foo(); bar();`
			Stmt::Expr(ExprStmt {
				expr: opt_parens!(box Expr::Seq(SeqExpr { exprs: seq_exprs, .. })),
				..
			}) => {
				for expr in seq_exprs {
					add_expr_stmt!(stmts, expr);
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

			// Stmt::For(ForStmt {
			// 	init: Some(VarDeclOrExpr::Expr(opt_parens!(box Expr::Seq(SeqExpr { exprs, .. })))),
			// 	test,
			// 	update,
			// 	body,
			// 	..
			// }) => {
			// 	let mut init_exprs: Vec<Box<Expr>> = vec![];

			// 	for (i, expr) in exprs.iter().enumerate() {
			// 		match expr {
			// 			box Expr::Assign(AssignExpr {
			// 				left: PatOrExpr::Pat(box Pat::Ident(BindingIdent { id: ident, .. })) | PatOrExpr::Expr(box Expr::Ident(ident) | box Expr::Member(MemberExpr { obj: box Expr::Ident(ident), .. })),
			// 				..
			// 			}) => {
			// 				let mut v = VariableUseFinder { look: ident.to_id(), found: false };

			// 				test.visit_with(&mut v);
			// 				if !v.found {
			// 					update.visit_with(&mut v);
			// 				}

			// 				if v.found {
			// 					init_exprs.push(expr.clone())
			// 				} else {
			// 					// if 

			// 					let mut iter2 = exprs.iter();
			// 					let _ = iter2.advance_by(i);
			// 					if iter2.any(|inner_expr| {
			// 						println!("{:#?}", inner_expr);
			// 						inner_expr.visit_with(&mut v);
			// 						println!("{}", v.found);
			// 						v.found
			// 					}) {
			// 						init_exprs.push(expr.clone())
			// 					} else {
			// 						add_expr_stmt!(stmts, expr)
			// 					}
			// 				}
			// 			}

			// 			_ => add_expr_stmt!(stmts, expr),
			// 		};
			// 	}

			// 	let mut new_for = Stmt::For(ForStmt {
			// 		init: if init_exprs.is_empty() {
			// 			None
			// 		} else {
			// 			Some(VarDeclOrExpr::Expr(if init_exprs.len() == 1 {
			// 				init_exprs[0].clone()
			// 			} else {
			// 				Box::new(Expr::Seq(SeqExpr {
			// 					exprs: init_exprs.to_vec(),
			// 					span: DUMMY_SP,
			// 				}))
			// 			}))
			// 		},
			// 		test: test.clone(),
			// 		update: update.clone(),
			// 		body: body.clone(),
			// 		span: DUMMY_SP,
			// 	});

			// 	self.convert_while_loop(&mut new_for);

			// 	stmts.push(new_for)
			// }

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

	pub fn desequence_stmts(&mut self, stmts: &mut Vec<Stmt>) {
		let mut stmts_updated = Vec::with_capacity(stmts.len());

		for mut stmt in stmts.drain(..) {
			match stmt {
				// converts a sequence of expressions into normal statements
				stmt_match!() => {
					self.desequence_stmt(&mut stmt, &mut stmts_updated);
				}

				_ => stmts_updated.push(stmt),
			}
		}

		for mut stmt in stmts_updated.iter_mut() {
			self.visit_mut_stmt(&mut stmt);
		}

		*stmts = stmts_updated;
	}

	/// Creates block statements, so that sequences can be separated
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

	/// Creates a block statement for the body of an arrow function if needed
	/// to desequence it
	pub fn make_arrow_fn_block(&mut self, expr: &mut Expr) {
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

// transform_test!(
// 	for_init,
// 	r#"{
// 		for (a = t.length - 1, n = 0; a >= 0; a -= 3) {}
// 	}"#,
// 	r#"{
// 		n = 0;
// 		for (a = t.length - 1; a >= 0; a -= 3) {}
// 	}"#
// );

// transform_test!(
// 	for_init_used,
// 	r#"{
// 		for (a = 1, b = [1,2,3][a]; b == 2; b--) {}
// 	}"#,
// 	r#"{
// 		for (a = 1, b = [1,2,3][a]; b == 2; b--) {}
// 	}"#
// );
