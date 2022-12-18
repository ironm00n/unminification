use swc_core::ecma::{
	ast::*,
	atoms::{js_word, JsWord},
};

use crate::{add_to_rename_self, TransformWebpackVisitor};

const FN_NAME: &str = "_arrayLikeToArray";
const PARAM_0: &str = "arr";
const PARAM_1: &str = "len";
const FOR_LOOP_INDEX: &str = "index";
const FOR_LOOP_ARRAY: &str = "arr2";

// function _arrayLikeToArray(arr, len) {
// 	(null == len || len > arr.length) && (len = arr.length); // this is just an if statement
// 	for (var index = 0, arr2 = new Array(len); index < len; index++) arr2[index] = arr[index];
// 	return arr2;
// }

impl TransformWebpackVisitor<'_, '_> {
	#[allow(illegal_floating_point_literal_pattern)]
	pub fn array_like_to_array(&mut self, e: &mut FnDecl) -> bool {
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
				[Param { pat: Pat::Ident(arr_param), .. }, Param { pat: Pat::Ident(len_param), .. }] => match &mut stmts[..] {
					[Stmt::Expr(ExprStmt {
						expr:
							box Expr::Bin(BinExpr {
								op: op!("&&"),
								left: box Expr::Paren(ParenExpr {
									expr: box Expr::Bin(BinExpr {
										op: op!("||"),
										left: box Expr::Bin(BinExpr {
											op: op!("=="),
											left: box Expr::Lit(Lit::Null(_)),
											right: box Expr::Ident(bin_left_left_right),
											..
										}),
										right: box Expr::Bin(BinExpr {
											op: op!(">"),
											left: box Expr::Ident(bin_left_right_left),
											right: box Expr::Member(MemberExpr {
												obj: box Expr::Ident(bin_left_right_right),
												prop: MemberProp::Ident(Ident { sym: js_word!("length"), .. }),
												..
											}),
											..
										}),
										..
									}),
									..
								}),
								right: box Expr::Paren(ParenExpr {
									expr: box Expr::Assign(AssignExpr {
										op: op!("="),
										left: PatOrExpr::Pat(box Pat::Ident(bin_right_left)),
										right: box Expr::Member(MemberExpr {
											obj: box Expr::Ident(bin_right_right),
											prop: MemberProp::Ident(Ident { sym: js_word!("length"), .. }),
											..
										}),
										..
									}),
									..
								}),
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
					})] if bin_left_left_right.to_id() == len_param.to_id() && bin_left_right_left.to_id() == len_param.to_id() && bin_left_right_right.to_id() == arr_param.to_id() && bin_right_left.to_id() == len_param.to_id() && bin_right_right.to_id() == arr_param.to_id() => match &mut for_init_delcs[..] {
						[VarDeclarator {
							name: Pat::Ident(for_index),
							init: Option::Some(box Expr::Lit(Lit::Num(Number { value: 0.0, .. }))),
							..
						}, VarDeclarator {
							name: Pat::Ident(for_arr2),
							init: Option::Some(box Expr::New(NewExpr {
								callee: box Expr::Ident(Ident { sym: js_word!("Array"), .. }),
								args: Some(for_decl_init_args),
								..
							})),
							..
						}] if for_test_left.to_id() == for_index.to_id() && for_test_right.to_id() == len_param.to_id() && for_update_arg.to_id() == for_index.to_id() && return_arg.to_id() == for_arr2.to_id() => match &mut for_decl_init_args[..] {
							[ExprOrSpread {
								expr: box Expr::Ident(for_init_decl2_init_args),
								..
							}] if for_init_decl2_init_args.to_id() == len_param.to_id() => {
								add_to_rename_self!(self, "_arrayLikeToArray", fn_name, FN_NAME);
								add_to_rename_self!(self, "_arrayLikeToArray-param0", arr_param, PARAM_0);
								add_to_rename_self!(self, "_arrayLikeToArray-param1", len_param, PARAM_1);
								add_to_rename_self!(self, "_arrayLikeToArray-for0", for_index, FOR_LOOP_INDEX);
								add_to_rename_self!(self, "_arrayLikeToArray-for1", for_arr2, FOR_LOOP_ARRAY);
								return true;
							}
							_ => false,
						},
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
