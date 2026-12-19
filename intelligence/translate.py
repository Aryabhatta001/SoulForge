"""Translate a bounded subset of Python string programs without executing Python."""
import ast
import re
import warnings
from hashlib import sha256


def require(condition, node, message):
    if not condition:
        raise ValueError(f"line {node.lineno}: {message}")


def literal(text):
    # Never interpolate user text into a format string or an identifier.
    return '"' + ''.join(c if ' ' <= c <= '~' and c not in '"\\'
                         else '\\u{%x}' % ord(c) for c in text) + '"'


class Translator:
    def __init__(self):
        self.functions = {}
        self.budget = 65536

    def expr(self, node, args):
        self.budget -= 1
        require(self.budget >= 0, node, "expression budget exceeded")
        if isinstance(node, ast.Constant) and isinstance(node.value, str):
            result = (literal(node.value) + ".to_owned()", node.value)
        elif isinstance(node, ast.Name) and node.id in args:
            i, value = args[node.id]
            result = (f"arg{i}.clone()", value)
        elif isinstance(node, ast.JoinedStr):
            parts = []
            for item in node.values:
                if isinstance(item, ast.FormattedValue):
                    require(item.conversion == -1 and item.format_spec is None, item,
                            "format conversions and specifiers are unsupported")
                    item = item.value
                parts.append(self.expr(item, args))
            result = self.concat(parts)
        elif isinstance(node, ast.BinOp) and isinstance(node.op, ast.Add):
            result = self.concat([self.expr(node.left, args), self.expr(node.right, args)])
        elif isinstance(node, ast.Call) and isinstance(node.func, ast.Name) and node.func.id in self.functions:
            name, params, body = self.functions[node.func.id]
            require(not node.keywords and len(node.args) == len(params), node, "wrong arguments")
            pairs = [self.expr(child, args) for child in node.args]
            values = {p: (i, pairs[i][1]) for i, p in enumerate(params)}
            _, value = self.expr(body, values)
            result = (name + "(" + ", ".join(code for code, _ in pairs) + ")", value)
        else:
            raise ValueError(f"line {node.lineno}: unsupported {type(node).__name__}")
        self.budget -= len(result[1])
        require(self.budget >= 0, node, "output budget exceeded")
        return result

    @staticmethod
    def concat(parts):
        if not parts:
            return "String::new()", ""
        return ("[" + ", ".join(code for code, _ in parts) + "].concat()",
                "".join(value for _, value in parts))

    def function(self, node):
        a = node.args
        require(not (node.decorator_list or node.returns or node.type_params or a.defaults
                     or a.vararg or a.kwarg or a.kwonlyargs or a.posonlyargs)
                and all(p.annotation is None for p in a.args)
                and len(node.body) == 1 and isinstance(node.body[0], ast.Return)
                and node.body[0].value is not None, node, "expected a single string return")
        params = [p.arg for p in a.args]
        reserved = {"print", "__name__", *self.functions}
        require(node.name not in reserved and len(set(params)) == len(params)
                and not reserved.intersection(params), node, "duplicate or shadowed name")
        body = node.body[0].value
        code, _ = self.expr(body, {p: (i, "") for i, p in enumerate(params)})
        name = f"function{len(self.functions)}"
        self.functions[node.name] = name, params, body
        signature = ", ".join(f"arg{i}: String" for i in range(len(params)))
        return f"fn {name}({signature}) -> String {{\n    {code}\n}}\n"

    def translate(self, data):
        if len(data) > 16384:
            raise ValueError("translation limit is 16 KiB")
        text = data.decode("utf-8-sig")
        for line in text.split("\n", 2)[:2]:
            if re.match(r"^[ \t\f]*#.*?coding[:=]", line):
                raise ValueError("remove encoding declarations and save as UTF-8")
        try:
            with warnings.catch_warnings():
                warnings.simplefilter("error")
                tree = ast.parse(text)
        except (SyntaxError, SyntaxWarning) as error:
            line = getattr(error, "lineno", None) or 1
            detail = getattr(error, "msg", None) or str(error)
            raise ValueError(f"line {line}: {detail}") from error
        functions, main, evidence = [], [], []
        guard = ast.dump(ast.parse('__name__ == "__main__"', mode="eval").body)
        for statement in tree.body:
            if isinstance(statement, ast.FunctionDef) and not main:
                functions.append(self.function(statement))
                continue
            if isinstance(statement, ast.If):
                require(ast.dump(statement.test) == guard and not statement.orelse,
                        statement, "only the main guard is supported")
                statements = statement.body
            else:
                statements = [statement]
            for item in statements:
                require(isinstance(item, ast.Expr) and isinstance(item.value, ast.Call)
                        and isinstance(item.value.func, ast.Name) and item.value.func.id == "print"
                        and not item.value.keywords, item, "expected print with positional strings")
                parts = [self.expr(arg, {}) for arg in item.value.args]
                code, value = self.concat([pair for i, part in enumerate(parts)
                                           for pair in ([(literal(" ") + ".to_owned()", " "), part]
                                                        if i else [part])])
                main.append('    println!("{}", ' + code + ');')
                evidence.append({"line": item.lineno, "stdout": value + "\n"})
        if not main:
            raise ValueError("expected at least one print statement")
        rust = "\n".join(["#![forbid(unsafe_code)]", *functions, "fn main() {", *main, "}", ""])
        rust = rust.encode("utf-8")
        stdout = "".join(row["stdout"] for row in evidence)
        stdout.encode("utf-8")
        return rust, {"version": "1", "target": "linux-utf8", "stdout": stdout,
                      "stderr": "", "exit_code": 0, "evidence": evidence,
                      "source_sha256": sha256(data).hexdigest(), "rust_sha256": sha256(rust).hexdigest()}
