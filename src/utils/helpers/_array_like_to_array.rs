use crate::{add_to_rename_self, ident_eq, module_test, opt_paren, TransformWebpackVisitor};
use swc_core::ecma::ast::*;

const FN_NAME: &str = "_arrayLikeToArray";
const PARAM_0: &str = "arr";
const PARAM_1: &str = "len";
const FOR_LOOP_INDEX: &str = "index";
const FOR_LOOP_ARRAY: &str = "arr2";

// function _arrayLikeToArray(arr, len) {
// 	if (null == len || len > arr.length) len = arr.length;
// 	for (var index = 0, arr2 = new Array(len); index < len; index++) arr2[index] = arr[index];
// 	return arr2;
// }

impl TransformWebpackVisitor {
	pub fn _array_like_to_array(&mut self, e: &mut FnDecl) -> bool {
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
				[Param { pat: Pat::Ident(arr_param), .. }, Param { pat: Pat::Ident(len_param), .. }] => {
					match &mut stmts[..] {
						[Stmt::If(IfStmt {
							test: opt_paren!(
								box Expr::Bin(BinExpr {
									op: op!("||"),
									left: box Expr::Bin(BinExpr {
										op: op!("=="),
										left: box Expr::Ident(bin_left_left_right),
										right: box Expr::Lit(Lit::Null(_)),
										..
									}),
									right: box Expr::Bin(BinExpr {
										op: op!(">"),
										left: box Expr::Ident(bin_left_right_left),
										right: box Expr::Member(MemberExpr {
											obj: box Expr::Ident(bin_left_right_right_obj),
											prop: MemberProp::Ident(bin_left_right_right_prop), // length
											..
										}),
										..
									}),
									..
								})
							),
							cons: box Stmt::Expr(ExprStmt {
								expr: opt_paren!(
									box Expr::Assign(AssignExpr {
										op: op!("="),
										left: AssignTarget::Simple(SimpleAssignTarget::Ident(bin_right_left)),
										right: box Expr::Member(MemberExpr {
											obj: box Expr::Ident(bin_right_right_obj),
											prop: MemberProp::Ident(bin_right_right_prop), // length
											..
										}),
										..
									})
								),
								..
							}),
							..
						}), Stmt::For(ForStmt {
							init: Option::Some(VarDeclOrExpr::VarDecl(box VarDecl { decls: for_init_delcs, .. })),
							test: Option::Some(box Expr::Bin(BinExpr {
								op: op!("<"),
								left: box Expr::Ident(for_test_left),
								right: box Expr::Ident(for_test_right),
								..
							})),
							update: Option::Some(box Expr::Update(UpdateExpr {
								op: op!("++"),
								prefix: false,
								arg: box Expr::Ident(for_update_arg),
								..
							})),
							..
						}), Stmt::Return(ReturnStmt {
							arg: Option::Some(box Expr::Ident(return_arg)),
							..
						})]
							if ident_eq!(bin_left_left_right, len_param) && ident_eq!(bin_left_right_left, len_param) && ident_eq!(bin_left_right_right_obj, arr_param) && ident_eq!(bin_left_right_right_prop, "length") && ident_eq!(bin_right_left, len_param) && ident_eq!(bin_right_right_obj, arr_param) && ident_eq!(bin_right_right_prop, "length") =>
						{
							match &mut for_init_delcs[..] {
								[VarDeclarator {
									name: Pat::Ident(for_index),
									init: Option::Some(box Expr::Lit(Lit::Num(Number { value: 0.0, .. }))),
									..
								}, VarDeclarator {
									name: Pat::Ident(for_arr2),
									init: Option::Some(box Expr::New(NewExpr {
										callee: box Expr::Ident(for_decl_init_callee), // Array
										args: Some(for_decl_init_args),
										..
									})),
									..
								}] if ident_eq!(for_test_left, for_index) && ident_eq!(for_test_right, len_param) && ident_eq!(for_update_arg, for_index) && ident_eq!(return_arg, for_arr2) && ident_eq!(for_decl_init_callee, "Array") => match &mut for_decl_init_args[..] {
									[ExprOrSpread {
										expr: box Expr::Ident(for_init_decl2_init_args),
										spread: Option::None,
									}] if ident_eq!(for_init_decl2_init_args, len_param) => {
										add_to_rename_self!(self, "_arrayLikeToArray", fn_name, FN_NAME, true);
										add_to_rename_self!(self, "_arrayLikeToArray-param0", arr_param, PARAM_0, true);
										add_to_rename_self!(self, "_arrayLikeToArray-param1", len_param, PARAM_1, true);
										add_to_rename_self!(self, "_arrayLikeToArray-for0", for_index, FOR_LOOP_INDEX, true);
										add_to_rename_self!(self, "_arrayLikeToArray-for1", for_arr2, FOR_LOOP_ARRAY, true);
										return true;
									}
									_ => false,
								},
								_ => false,
							}
						}
						_ => false,
					}
				}
				_ => false,
			},
			_ => false,
		}
	}
}

module_test!(
	_array_like_to_array,
	r#"function o(e, t) {
		(null == t || t > e.length) && (t = e.length);
		for (var n = 0, r = new Array(t); n < t; n++) r[n] = e[n];
		return r;
	}"#,
	r#"function _arrayLikeToArray(arr, len) {
		if (len == null || len > arr.length) len = arr.length;
		for (var index = 0, arr2 = new Array(len); index < len; index++) arr2[index] = arr[index];
		return arr2;
	}"#
);
