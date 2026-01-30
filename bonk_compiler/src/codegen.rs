// code generator for bonk -> ARM64 assembly

use crate::parser::{Expr, Function, Program};
use std::collections::HashMap;

pub fn generate(program: &Program) -> String {
    let mut output = String::new();
    
    // Assembly header
    output.push_str(".global _main\n");
    output.push_str(".align 2\n\n");
    
    // Generate each function
    for func in &program.functions {
        output.push_str(&generate_function(func));
    }
    
    output
}

struct CodegenContext {
    variables: HashMap<String, i32>, // variable name -> stack offset
    stack_offset: i32,
    label_counter: usize,
}

impl CodegenContext {
    fn new() -> Self {
        CodegenContext {
            variables: HashMap::new(),
            stack_offset: 0,
            label_counter: 0,
        }
    }
    
    fn get_label(&mut self, prefix: &str) -> String {
        self.label_counter += 1;
        format!("{}_{}", prefix, self.label_counter)
    }
    
    fn allocate_variable(&mut self, name: String) -> i32 {
        self.stack_offset -= 8; // 8 bytes per variable
        self.variables.insert(name, self.stack_offset);
        self.stack_offset
    }
    
    fn get_variable(&self, name: &str) -> Option<i32> {
        self.variables.get(name).copied()
    }
}

fn generate_function(func: &Function) -> String {
    let mut output = String::new();
    let mut ctx = CodegenContext::new();
    
    // Function label (with underscore for macOS)
    output.push_str(&format!("_{}:\n", func.name));
    
    // Prologue - save frame pointer and link register
    output.push_str("    stp x29, x30, [sp, #-16]!\n");
    output.push_str("    mov x29, sp\n");
    
    // Reserve space for variables (we'll calculate this properly later)
    // For now, reserve 256 bytes
    output.push_str("    sub sp, sp, #256\n");
    
    // For main function, save argc and argv
    if func.name == "main" {
        output.push_str("    str x0, [x29, #-8]\n");   // Save argc at [x29, #-8]
        output.push_str("    str x1, [x29, #-16]\n");  // Save argv at [x29, #-16]
    }
    
    // Generate the function body
    output.push_str(&generate_expr_ctx(&func.body, &mut ctx));
    
    // Result should be in x0 already (our convention)
    
    // Epilogue - restore stack and return
    output.push_str("    add sp, sp, #256\n");
    output.push_str("    ldp x29, x30, [sp], #16\n");
    output.push_str("    ret\n\n");
    
    output
}

fn generate_expr_ctx(expr: &Expr, ctx: &mut CodegenContext) -> String {
    let mut output = String::new();
    
    match expr {
        Expr::Number(n) => {
            // Load immediate number into register
            output.push_str(&format!("    mov x0, #{}\n", n));
        }
        
        Expr::Id(name) => {
            // Load variable from stack
            if let Some(offset) = ctx.get_variable(name) {
                output.push_str(&format!("    ldr x0, [x29, #{}]\n", offset));
            } else {
                panic!("Undefined variable: {}", name);
            }
        }
        
        Expr::Let(name, value) => {
            // Evaluate the value
            output.push_str(&generate_expr_ctx(value, ctx));
            
            // Allocate or update variable
            let offset = if let Some(off) = ctx.get_variable(name) {
                off
            } else {
                ctx.allocate_variable(name.clone())
            };
            
            // Store to stack
            output.push_str(&format!("    str x0, [x29, #{}]\n", offset));
        }
        
        Expr::While(condition, body) => {
            let loop_start = ctx.get_label("L_while_start");
            let loop_end = ctx.get_label("L_while_end");
            
            // Loop start
            output.push_str(&format!("{}:\n", loop_start));
            
            // Evaluate condition
            output.push_str(&generate_expr_ctx(condition, ctx));
            
            // Check if false (0)
            output.push_str("    cmp x0, #0\n");
            output.push_str(&format!("    b.eq {}\n", loop_end));
            
            // Execute body
            for expr in body {
                output.push_str(&generate_expr_ctx(expr, ctx));
            }
            
            // Jump back to start
            output.push_str(&format!("    b {}\n", loop_start));
            
            // Loop end
            output.push_str(&format!("{}:\n", loop_end));
            output.push_str("    mov x0, #0\n"); // while returns 0
        }
        
        Expr::Block(exprs) => {
            // Execute all expressions, return the last one
            for (i, expr) in exprs.iter().enumerate() {
                output.push_str(&generate_expr_ctx(expr, ctx));
                // Don't need to preserve result except for last one
            }
        }
        
        Expr::FunctionCall(name, args) => {
            match name.as_str() {
                "add" | "sub" | "mul" | "div" | "mod" | "eq" | "lt" | "gt" | "lte" | "gte" => {
                    // Binary operations
                    output.push_str(&generate_expr_ctx(&args[0], ctx));
                    output.push_str("    str x0, [sp, #-16]!\n");
                    output.push_str(&generate_expr_ctx(&args[1], ctx));
                    output.push_str("    mov x1, x0\n");
                    output.push_str("    ldr x0, [sp], #16\n");
                    
                    match name.as_str() {
                        "add" => output.push_str("    add x0, x0, x1\n"),
                        "sub" => output.push_str("    sub x0, x0, x1\n"),
                        "mul" => output.push_str("    mul x0, x0, x1\n"),
                        "div" => output.push_str("    sdiv x0, x0, x1\n"),
                        "mod" => {
                            output.push_str("    sdiv x2, x0, x1\n");
                            output.push_str("    msub x0, x2, x1, x0\n");
                        }
                        "eq" => {
                            output.push_str("    cmp x0, x1\n");
                            output.push_str("    cset x0, eq\n");
                        }
                        "lt" => {
                            output.push_str("    cmp x0, x1\n");
                            output.push_str("    cset x0, lt\n");
                        }
                        "gt" => {
                            output.push_str("    cmp x0, x1\n");
                            output.push_str("    cset x0, gt\n");
                        }
                        "lte" => {
                            output.push_str("    cmp x0, x1\n");
                            output.push_str("    cset x0, le\n");
                        }
                        "gte" => {
                            output.push_str("    cmp x0, x1\n");
                            output.push_str("    cset x0, ge\n");
                        }
                        _ => unreachable!()
                    }
                }
                "print" => {
                    output.push_str(&generate_expr_ctx(&args[0], ctx));
                    output.push_str("    str x0, [sp, #-16]!\n");
                    output.push_str("    adrp x0, fmt@PAGE\n");
                    output.push_str("    add x0, x0, fmt@PAGEOFF\n");
                    output.push_str("    bl _printf\n");
                    output.push_str("    add sp, sp, #16\n");
                    output.push_str("    mov x0, #0\n");
                }
                "input" => {
                    // Get first command line argument and parse it to integer
                    // argv is at [x29, #-16], argv[0] is program name, argv[1] is first arg
                    output.push_str("    ldr x0, [x29, #-16]\n");  // Load argv
                    output.push_str("    ldr x0, [x0, #8]\n");     // Load argv[1] (skip argv[0])
                    output.push_str("    bl _atoi\n");             // Call atoi to parse string
                }
                _ => panic!("Unknown function: {}", name),
            }
        }
        
        Expr::If(cond, then_branch, else_branch) => {
            let else_label = ctx.get_label("L_else");
            let end_label = ctx.get_label("L_end");
            
            // Evaluate condition
            output.push_str(&generate_expr_ctx(cond, ctx));
            
            // Check if x0 is zero (false)
            output.push_str("    cmp x0, #0\n");
            output.push_str(&format!("    b.eq {}\n", else_label));
            
            // Then branch
            output.push_str(&generate_expr_ctx(then_branch, ctx));
            output.push_str(&format!("    b {}\n", end_label));
            
            // Else branch
            output.push_str(&format!("{}:\n", else_label));
            output.push_str(&generate_expr_ctx(else_branch, ctx));
            
            // End
            output.push_str(&format!("{}:\n", end_label));
        }
    }
    
    output
}

pub fn generate_with_data(program: &Program) -> String {
    let mut output = generate(program);
    
    // Add data section with format string for printf
    output.push_str("\n.data\n");
    output.push_str("fmt: .asciz \"%lld\\n\"\n");
    
    output
}
