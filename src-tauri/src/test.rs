use std::collections::HashMap;

// === データ構造定義 === (課題4)

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Span {
    pub line: usize,
    pub col: usize,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Type {
    Int,
    Bool,
    // 変数定義のために、名前そのものをスタックに積めるようにする
    Sym(String),
    // ブロックは中身のトークン列を持ち、実行時に展開される
    Block(Vec<Token>),
}


#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Token {
    pub kind: TokenKind,
    pub span: Span,
}


#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TokenKind {
    Int(i32),
    Bool(bool),
    Op(String),
    Sym(String),
    Quoted(String),
    Block(Vec<Token>),
}

// === 型環境 ===
#[derive(Clone)]
struct TypeEnv {
    // 変数名 -> 型
    vars: HashMap<String, Type>,
}

impl TypeEnv {
    fn new() -> Self {
        Self { vars: HashMap::new() }
    }
}

// === 型チェッカー (Core Logic) ===

// 変更点: 現在のスタック(stack)を受け取り、実行後のスタックを返す
fn check(tokens: &[Token], env: &mut TypeEnv, mut stack: Vec<Type>) -> Result<Vec<Type>, String> {
    
    for token in tokens {
        match &token.kind {
            TokenKind::Int(_) => stack.push(Type::Int),
            TokenKind::Bool(_) => stack.push(Type::Bool),
            // /x は Sym型としてスタックに積む
            TokenKind::Quoted(s) => stack.push(Type::Sym(s.clone())),
            // ブロック定義自体は、Block型としてスタックに積むだけ（実行はしない）
            TokenKind::Block(inner_tokens) => stack.push(Type::Block(inner_tokens.clone())),
            
            // 変数参照 (x)
            TokenKind::Sym(name) => {
                if let Some(ty) = env.vars.get(name) {
                    stack.push(ty.clone());
                } else {
                    return Err(format!("Undefined variable '{}' at {:?}", name, token.span));
                }
            }

            // 演算子と制御構文
            TokenKind::Op(op) => match op.as_str() {
                "+" => {
                    // (課題5)
                    let rhs = stack.pop().ok_or("Stack underflow")?;
                    let lhs = stack.pop().ok_or("Stack underflow")?;
                    if lhs == Type::Int && rhs == Type::Int {
                        stack.push(Type::Int);
                    } else {
                        return Err(format!("Type mismatch: {:?} + {:?} at {:?}", lhs, rhs, token.span));
                    }
                },
                "eq" => {
                    let rhs = stack.pop().ok_or("Stack underflow")?;
                    let lhs = stack.pop().ok_or("Stack underflow")?;
                    // 型が同じなら比較可能とする
                    if std::mem::discriminant(&lhs) == std::mem::discriminant(&rhs) {
                        stack.push(Type::Bool);
                    } else {
                        return Err(format!("Cannot compare different types at {:?}", token.span));
                    }
                },
                "def" => {
                    // スタック: [値, 名前(/x)] -> env更新
                    let value_type = stack.pop().ok_or("Stack underflow (def needs name)") ?;
                    let name_type = stack.pop().ok_or("Stack underflow (def needs name)") ?;

                    if let Type::Sym(name_str) = name_type {
                        env.vars.insert(name_str, value_type);
                    } else {
                        return Err(format!("def requires a symbol name (/x), got {:?} at {:?}", name_type, token.span));
                    }
                },
                "if" => {
                    // (課題6) ifの厳密な実装
                    // スタック: [cond, true_block, false_block] (PostScript風)
                    let false_node = stack.pop().ok_or("Stack underflow (if needs false block)")?;
                    let true_node = stack.pop().ok_or("Stack underflow (if needs true block)")?;
                    let cond = stack.pop().ok_or("Stack underflow (if needs condition)")?;

                    if cond != Type::Bool {
                        return Err(format!("if condition must be Bool at {:?}", token.span));
                    }

                    // ブロックの中身を取り出す
                    let (true_tokens, false_tokens) = match (true_node, false_node) {
                        (Type::Block(t), Type::Block(f)) => (t, f),
                        _ => return Err("if requires two blocks".to_string()),
                    };

                    // [重要] 分岐チェック
                    // 現在のスタックを複製して、それぞれのルートでシミュレーションする
                    let true_stack_result = check(&true_tokens, &mut env.clone(), stack.clone())?;
                    let false_stack_result = check(&false_tokens, &mut env.clone(), stack.clone())?;

                    // スタックの状態（数と型）が完全に一致するか検証（単一化）
                    if true_stack_result != false_stack_result {
                        return Err(format!(
                            "Type Mismatch in branches at {:?}:\n True path produces: {:?}\n False path produces: {:?}", 
                            token.span, true_stack_result, false_stack_result
                        ));
                    }

                    // 一致したスタック状態を採用して続行
                    stack = true_stack_result;
                },
                _ => return Err(format!("Unknown op '{}'", op)),
            }
        }
    }

    Ok(stack)
}

// === エントリーポイント ===

fn main() {
    // プログラム例: 
    // /x 10 def          (xを10と定義)
    // /y 20 def          (yを20と定義)
    // x y eq             (10 == 20 -> Bool)
    // { x } { y } if     (Boolが真ならx(Int), 偽ならy(Int) -> 結果はInt)
    
    let tokens = vec![
        // /x 10 def
        Token { kind: TokenKind::Quoted("x".to_string()), span: Span { line: 1, col: 1 } },
        Token { kind: TokenKind::Int(10), span: Span { line: 1, col: 4 } },
        Token { kind: TokenKind::Op("def".to_string()), span: Span { line: 1, col: 7 } },
        
        // /y 20 def
        Token { kind: TokenKind::Quoted("y".to_string()), span: Span { line: 2, col: 1 } },
        Token { kind: TokenKind::Int(20), span: Span { line: 2, col: 4 } },
        Token { kind: TokenKind::Op("def".to_string()), span: Span { line: 2, col: 7 } },

        // x y eq
        Token { kind: TokenKind::Sym("x".to_string()), span: Span { line: 3, col: 1 } },
        Token { kind: TokenKind::Sym("y".to_string()), span: Span { line: 3, col: 3 } },
        Token { kind: TokenKind::Op("eq".to_string()), span: Span { line: 3, col: 5 } },

        // { x } { y } if
        Token { kind: TokenKind::Block(vec![
            Token { kind: TokenKind::Sym("x".to_string()), span: Span { line: 4, col: 3 } }
        ]), span: Span { line: 4, col: 1 } },
        Token { kind: TokenKind::Block(vec![
            Token { kind: TokenKind::Sym("y".to_string()), span: Span { line: 4, col: 7 } }
        ]), span: Span { line: 4, col: 5 } },
        Token { kind: TokenKind::Op("if".to_string()), span: Span { line: 4, col: 10 } },
    ];

    let mut env = TypeEnv::new();
    // 初期スタックは空
    match check(&tokens, &mut env, vec![]) {
        Ok(final_stack) => println!("Check OK. Final Stack: {:?}", final_stack),
        Err(e) => eprintln!("Check Failed: {}", e),
    }
}