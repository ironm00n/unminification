use swc_core::{common::DUMMY_SP, ecma::ast::*};

use crate::{opt_paren, opt_parens, transform_test};

use super::TransformVisitor;

// todo:
// - return (foo = ...).bar()
//

macro_rules! stmt_match {
	() => {};
}

impl TransformVisitor {
	pub fn deassignment_stmts(&mut self, stmts: &mut Vec<Stmt>) {
		let mut stmts_updated = Vec::with_capacity(stmts.len());

		for mut stmt in stmts.drain(..) {
			match stmt {
				Stmt::Return(ReturnStmt {
					arg: Some(
						opt_paren!(
							box Expr::Assign(AssignExpr {
								op: op!("="),
								left: AssignTarget::Simple(..),
								..
							})
						),
					),
					..
				})
				| Stmt::Return(ReturnStmt {
					arg: Some(
						opt_parens!(
							box Expr::Call(CallExpr {
								callee: Callee::Expr(
									opt_parens!(
										box Expr::Assign(AssignExpr {
											op: op!("="),
											left: AssignTarget::Simple(..),
											..
										})
									),
								),
								..
							})
						),
					),
					..
				}) => {
					self.deassignment_stmt(&mut stmt, &mut stmts_updated);
				}

				_ => stmts_updated.push(stmt),
			}
		}

		*stmts = stmts_updated;
	}

	fn deassignment_stmt(&mut self, stmt: &mut Stmt, stmts: &mut Vec<Stmt>) {
		match stmt {
			Stmt::Return(ReturnStmt {
				arg: Some(
					opt_paren!(
						box Expr::Assign(AssignExpr {
							op: op @ op!("="), // TODO: is it valid to support other operators? I think so
							left: AssignTarget::Simple(left),
							right,
							..
						})
					),
				),
				..
			}) => {
				stmts.push(Stmt::Expr(ExprStmt {
					expr: Box::new(Expr::Assign(AssignExpr {
						op: *op,
						left: AssignTarget::Simple(left.clone()),
						right: right.clone(),
						span: DUMMY_SP,
					})),
					span: DUMMY_SP,
				}));

				stmts.push(Stmt::Return(ReturnStmt {
					arg: Some(Box::new(simple_assign_target_to_expr(&left))),
					span: DUMMY_SP,
				}))
			}
			Stmt::Return(ReturnStmt {
				arg: Some(
					opt_parens!(
						box Expr::Call(CallExpr {
							callee: Callee::Expr(
								opt_parens!(
									box Expr::Assign(AssignExpr {
										op: op @ op!("="), // TODO: other operators
										left: AssignTarget::Simple(left),
										right,
										..
									})
								),
							),
							args,
							..
						})
					),
				),
				..
			}) => {
				stmts.push(Stmt::Expr(ExprStmt {
					expr: Box::new(Expr::Assign(AssignExpr {
						op: *op,
						left: AssignTarget::Simple(left.clone()),
						right: right.clone(),
						span: DUMMY_SP,
					})),
					span: DUMMY_SP,
				}));

				stmts.push(Stmt::Return(ReturnStmt {
					arg: Some(Box::new(Expr::Call(CallExpr {
						callee: Callee::Expr(Box::new(simple_assign_target_to_expr(&left))),
						args: args.clone(),
						span: DUMMY_SP,
						type_args: None,
					}))),
					span: DUMMY_SP,
				}))
			}
			_ => stmts.push(stmt.clone()),
		}
	}
}

fn simple_assign_target_to_expr(sat: &SimpleAssignTarget) -> Expr {
	match sat {
		SimpleAssignTarget::Ident(BindingIdent { id: ident, .. }) => Expr::Ident(ident.clone()),
		SimpleAssignTarget::Member(member) => Expr::Member(member.clone()), // this is not always correct and assumes that getters return same as what is provided to setter
		SimpleAssignTarget::SuperProp(super_prop) => Expr::SuperProp(super_prop.clone()),
		SimpleAssignTarget::Paren(paren) => Expr::Paren(paren.clone()),
		SimpleAssignTarget::OptChain(opt_chain) => Expr::OptChain(opt_chain.clone()),

		_ => panic!("no ts"),
	}
}

transform_test!(
	deassignment_ret,
	r#"function foo() {
		var a;
		return a = 1;
	}
	function bar() {
		var a;
		return (a = 1);
	}
	"#,
	r#"
	function foo() {
		var a;
		a = 1;
		return a;
	}
	function bar() {
		var a;
		a = 1;
		return a;
	}
	"#
);

transform_test!(
	deassignment_ret_call,
	r#"function foo() {
		return (foo = Object.assign)();
	}
	"#,
	r#"
	function foo() {
		foo = Object.assign
		return foo();
	}
	"#
);
