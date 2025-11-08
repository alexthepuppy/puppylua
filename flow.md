# Parsing Flow

## 1. Lexer
This converts the source code into a semi-parsed structure of the text you put in. We don't care about semantic meaning yet, just "hey, that's a number, that's a plus, that's a word".

## 2. Tokenizer
This stage takes the lexemes generated, and attempts to "classify" the data. We notice a word says "and", let's replace it with an `And` symbol. 

## 3. Parser
Take the generated token list, and generate an AST representing the code, its functions and variables, etc. in a logical structure.

## Stage 4
### 4.1 JIT Runtime
A VM to directly run the generated AST

### 4.2 Compiling
Convert the AST into some sort of desired output.