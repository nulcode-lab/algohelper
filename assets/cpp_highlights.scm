((identifier) @variable.special (#match? @variable.special "^(cin|cout|cerr|clog|endl|std|string|vector|map|set|pair|queue|stack|deque|priority_queue|unordered_map|unordered_set|array|bitset|tuple|optional|variant|any|unique_ptr|shared_ptr|make_pair|make_shared|make_unique|sort|find|lower_bound|upper_bound|binary_search|reverse|swap|min|max|abs|push_back|emplace_back|size|begin|end|insert|erase|empty|clear|count|next_permutation|accumulate|memset|memcpy|printf|scanf|puts|getline|freopen|fopen|fclose)$"))
((identifier) @constant (#match? @constant "^[A-Z][A-Z\\d_]*$"))
(identifier) @variable

"break" @keyword
"case" @keyword
"const" @keyword
"continue" @keyword
"default" @keyword
"do" @keyword
"else" @keyword
"enum" @keyword
"extern" @keyword
"for" @keyword
"if" @keyword
"inline" @keyword
"return" @keyword
"sizeof" @keyword
"static" @keyword
"struct" @keyword
"switch" @keyword
"typedef" @keyword
"union" @keyword
"volatile" @keyword
"while" @keyword

"#define" @keyword
"#elif" @keyword
"#else" @keyword
"#endif" @keyword
"#if" @keyword
"#ifdef" @keyword
"#ifndef" @keyword
"#include" @keyword
(preproc_directive) @keyword

"--" @operator
"-" @operator
"-=" @operator
"->" @operator
"=" @operator
"!=" @operator
"*" @operator
"&" @operator
"&&" @operator
"+" @operator
"++" @operator
"+=" @operator
"<" @operator
"==" @operator
">" @operator
"||" @operator
"<=>" @operator
"." @punctuation.delimiter
"," @punctuation.delimiter
":" @punctuation.delimiter
";" @punctuation.delimiter

"{" @punctuation.bracket
"}" @punctuation.bracket
"(" @punctuation.bracket
")" @punctuation.bracket
"[" @punctuation.bracket
"]" @punctuation.bracket

(string_literal) @string
(system_lib_string) @string
(char_literal) @string

(null) @constant

(number_literal) @number

(field_identifier) @property
(statement_identifier) @label
(type_identifier) @type
(primitive_type) @type
(sized_type_specifier) @type

(call_expression function: (identifier) @function)
(call_expression function: (field_expression field: (field_identifier) @function))
(function_declarator declarator: (identifier) @function)
(preproc_function_def name: (identifier) @function.special)

(comment) @comment
