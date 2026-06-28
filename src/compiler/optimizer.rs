use crate::compiler::constants::*;
use crate::compiler::lexer::*;
use crate::compiler::parser::*;

/// Matches node names to a list of recursive cases where the AST should be flattened.
fn match_node_name(name: &String) -> bool {
    match name.as_str() {
        STATEMENT_LIST => true,
        PARAMETER_LIST => true,
        ARGUMENT_LIST => true,
        STATEMENT => true,
        ARRAY_ARGUMENTS => true,
        ELSE_STATEMENT => true,
        // BLOCK_EXPRESSION => true,
        EXPRESSION => true,
        NOISE_BLOCK => true,
        // PARAMETER => true,
        FLOAT => true,
        INT => true,
        ARRAY => true,
        LONG => true,
        VEC => true,
        POS => true,
        PERM => true,
        DENSE => true,
        BINARY_OPERATOR => true,
        UNARY_OPERATOR => true,
        TERM => true,
        TYPE => true,
        _ => false,
    }
}
/// Matches leaf to cases where it should be pruned.
fn prune_leaf(token_kind: &TokenKind) -> bool {
    match token_kind {
        TokenKind::Literal(_) => false,
        TokenKind::Identifier(_) => false,
        TokenKind::Type(_) => false,
        TokenKind::Operator(op) => {
            op == ASSIGN
        }
        _ => true,
    }
}

/// Flattens a CST to an AST
/// Prunes leaves and branch that are irrelevant to code generation
pub fn postprocess(ast: &AST) -> Option<AST> {
    let node: &Node;
    match ast {
        AST::Node(tree_node) => {
            node = tree_node;
        }
        AST::Leaf(leaf) => {
            // Leaf cannot be further flattened
            return if !prune_leaf(&leaf.kind) {
                Some(ast.clone())
            } else { None }
        }
    }
    let mut children: Vec<AST> = Vec::new();
    for child in &node.children {
        match child {
            AST::Leaf(leaf) => {
                if !prune_leaf(&leaf.kind) {
                    children.push(AST::Leaf(leaf.clone()));
                }
            }
            AST::Node(node) => {
                if match_node_name(&node.name) {
                    for child in &node.children {
                        if let Some(flattened) = postprocess(child) {
                            match &flattened {
                                AST::Node(flat_node) if match_node_name(&flat_node.name) => {
                                    children.extend(flat_node.children.clone());
                                }

                                _ => {
                                    children.push(flattened);
                                }
                            }
                        }
                    }
                } else {
                    if let Some(processed) = postprocess(child) {
                        children.push(processed);
                    }
                }
            }
        }
    }


    if children.is_empty() {
        None
    } else {
        Some(AST::Node(Node {
            name: node.name.clone(),
            children,
        }))
    }
}
