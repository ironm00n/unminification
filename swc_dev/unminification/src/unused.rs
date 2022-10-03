// let top_stmt = match e.as_mut_stmt() {
// 	Some(res) => res,
// 	_ => return,
// };
// let top_expr_stmt = match top_stmt.as_mut_expr() {
// 	Some(res) => res,
// 	_ => return,
// };
// let push_call = match top_expr_stmt.expr.as_mut_call() {
// 	Some(res) => res,
// 	_ => return,
// };
// let callee = match push_call.callee.as_expr() {
// 	Some(res) => res,
// 	_ => return,
// };
// let callee_mem = match callee.as_member() {
// 	Some(res) => res,
// 	_ => return,
// };
// let callee_mem_paren = match callee_mem.obj.as_paren() {
// 	Some(res) => res,
// 	_ => return,
// };
// let callee_mem_paren_assign = match callee_mem_paren.expr.as_assign() {
// 	Some(res) => res,
// 	_ => return,
// };
// if callee_mem_paren_assign.op != op!("=") {
// 	return;
// };
// let callee_assign_pat = match &callee_mem_paren_assign.left {
// 	PatOrExpr::Pat(res) => res,
// 	_ => return,
// };
// let callee_assign_pat_exp = match callee_assign_pat.as_expr() {
// 	Some(res) => res,
// 	_ => return,
// };
// let callee_assign_pat_exp_mem_exp = match callee_assign_pat_exp.as_member() {
// 	Some(res) => res,
// 	_ => return,
// };
// if !callee_assign_pat_exp_mem_exp.obj.is_this() {
// 	return;
// }
// let webpack_chunk_ident_right = match callee_assign_pat_exp_mem_exp.prop.as_ident() {
// 	Some(res) => res,
// 	_ => return,
// };
// if webpack_chunk_ident_right.sym.to_string() != "webpackChunkdiscord_app" {
// 	return;
// }
// let callee_assign_right_bin = match callee_mem_paren_assign.right.as_bin() {
// 	Some(res) => res,
// 	_ => return,
// };
// if callee_assign_right_bin.op != op!("||") {
// 	return;
// }
// let callee_mem_paren_assign_right_bin_mem_exp = match callee_assign_right_bin.left.as_member() {
// 	Some(res) => res,
// 	_ => return,
// };
// if !callee_mem_paren_assign_right_bin_mem_exp.obj.is_this() {
// 	return;
// }
// let webpack_chunk_ident_left = match callee_mem_paren_assign_right_bin_mem_exp.prop.as_ident() {
// 	Some(res) => res,
// 	_ => return,
// };
// if webpack_chunk_ident_left.sym.to_string() != "webpackChunkdiscord_app" {
// 	return;
// }
// if !callee_assign_right_bin.right.is_array() {
// 	return;
// }
// let callee_push_ident = match callee_mem.prop.as_ident() {
// 	Some(res) => res,
// 	_ => return,
// };
// if callee_push_ident.sym.to_string() != "push" {
// 	return;
// }

// let len = push_call.args.len();
// if len != 1 {
// 	println!("Too many arguments, received {} but only expected 1", len);
// 	return;
// }

// let arg = &mut push_call.args[0];

// let arg_arr = match arg.expr.as_mut_array() {
// 	Some(res) => res,
// 	_ => return,
// };

// let len = arg_arr.elems.len();
// if len != 2 && len != 3 {
// 	println!("Incorrect number of array elements, received {} but expected 2 or 3", len);
// 	return;
// }

// let first_elem = match &mut arg_arr.elems[0] {
// 	Some(res) => res,
// 	_ => return,
// };

// if !first_elem.expr.is_array() {
// 	return;
// }

// let second_elem = match &mut arg_arr.elems[1] {
// 	Some(res) => res,
// 	_ => return,
// };

// let obj = match second_elem.expr.as_mut_object() {
// 	Some(res) => res,
// 	_ => return,
// };

// for prop in &mut obj.props {
// 	let kv_prop = match prop.as_mut_prop() {
// 		Some(res) => res,
// 		_ => return,
// 	};
// 	let key_value = match kv_prop.as_mut_key_value() {
// 		Some(res) => res,
// 		_ => return,
// 	};

// 	if !key_value.key.is_num() {
// 		continue;
// 	}

// 	let arrow_fn = match key_value.value.as_mut_arrow() {
// 		Some(res) => res,
// 		_ => return,
// 	};

// 	let mut rename_map = HashMap::default();

// 	if arrow_fn.params.len() > 0 {
// 		let module_ident = match arrow_fn.params[0].as_mut_ident() {
// 			Some(res) => res,
// 			_ => return,
// 		};

// 		rename_map.insert(module_ident.id.to_id(), "module".into());
// 	}
// 	if arrow_fn.params.len() > 1 {
// 		let exports_ident = match arrow_fn.params[1].as_mut_ident() {
// 			Some(res) => res,
// 			_ => return,
// 		};

// 		rename_map.insert(exports_ident.id.to_id(), "exports".into());
// 	}
// 	if arrow_fn.params.len() > 2 {
// 		let require_ident = match arrow_fn.params[2].as_mut_ident() {
// 			Some(res) => res,
// 			_ => return,
// 		};

// 		rename_map.insert(require_ident.id.to_id(), "require".into());
// 	}
// 	arrow_fn.visit_mut_children_with(&mut rename(&rename_map));
// }
