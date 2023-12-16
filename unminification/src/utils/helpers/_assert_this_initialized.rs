use swc_core::ecma::{ast::*, atoms::js_word};

use crate::{add_to_rename_self, ident_eq, is_undefined, module_test, word_eq, TransformWebpackVisitor};

const FN_NAME: &str = "_assertThisInitialized";
const PARAM_0: &str = "self";

// function _assertThisInitialized(self) {
// 	if (undefined === self) throw new ReferenceError("this hasn't been initialised - super() hasn't been called");
// 	return self;
// }

// function _assertThisInitialized(self) {
// 	if (undefined === self) throw ReferenceError("this hasn't been initialised - super() hasn't been called");
// 	return self;
// }

impl TransformWebpackVisitor {
	#[allow(illegal_floating_point_literal_pattern)]
	pub fn _assert_this_initialized(&mut self, e: &mut FnDecl) -> bool {
		match e {
			FnDecl {
				ident: fn_name,
				function: box Function {
					params,
					body: Option::Some(BlockStmt { stmts, .. }),
					..
				},
				..
			} => match &mut params[..] {
				[Param { pat: Pat::Ident(self_param), .. }] => match &mut stmts[..] {
					[Stmt::If(IfStmt {
						test: box Expr::Bin(BinExpr {
							op: op!("==="),
							left: box is_undefined!(),
							right: box Expr::Ident(if_test_right), // self
							..
						}),
						cons: box Stmt::Throw(ThrowStmt {
							// sometimes doesn't use "new"
							arg: box Expr::New(NewExpr {
								callee: box Expr::Ident(Ident { sym: js_word!("ReferenceError"), .. }),
								args: Option::Some(args),
								..
							})
							| box Expr::Call(CallExpr {
								callee: Callee::Expr(box Expr::Ident(Ident { sym: js_word!("ReferenceError"), .. })),
								args,
								..
							}),
							..
						}),
						..
					}), Stmt::Return(ReturnStmt {
						arg: Option::Some(box Expr::Ident(ret)),
						..
					})] if ident_eq!(if_test_right, self_param) && ident_eq!(ret, self_param) => match &mut args[..] {
						[ExprOrSpread {
							expr: box Expr::Lit(Lit::Str(Str { value, .. })),
							spread: Option::None,
						}] if word_eq!(value, "this hasn't been initialised - super() hasn't been called") => {
							add_to_rename_self!(self, "_assertThisInitialized", fn_name, FN_NAME, true);
							add_to_rename_self!(self, "_assertThisInitialized-param0", self_param, PARAM_0, true);
							return true;
						}
						_ => false,
					},
					_ => false,
				},
				_ => false,
			},
			_ => false,
		}
	}
}

module_test!(
	_assert_this_initialized_new,
	r#"function a(e) {
		if (undefined === e) throw new ReferenceError("this hasn't been initialised - super() hasn't been called");
		return e;
	}"#,
	r#"function _assertThisInitialized(self) {
		if (undefined === self) throw new ReferenceError("this hasn't been initialised - super() hasn't been called");
		return self;
	}"#
);

module_test!(
	_assert_this_initialized_call,
	r#"function a(e) {
		if (undefined === e) throw ReferenceError("this hasn't been initialised - super() hasn't been called");
		return e;
	}"#,
	r#"function _assertThisInitialized(self) {
		if (undefined === self) throw ReferenceError("this hasn't been initialised - super() hasn't been called");
		return self;
	}"#
);
