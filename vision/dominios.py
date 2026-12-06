import json
import sys
import warnings

warnings.filterwarnings("ignore")

import sympy
from lcapy import Circuit, s


def netlist(componentes, simbolico):
    lineas = []
    for c in componentes:
        valor = "" if simbolico and c["simbolico"] else f" {c['valor']!r}"
        if c["tipo"] == "V":
            valor = ""
        if c["tipo"] == "W":
            lineas.append(f"W{c['nombre']} {c['a']} {c['b']}")
            continue
        if c["tipo"] == "E":
            lineas.append(f"E{c['nombre']} {c['a']} {c['b']} opamp {c['c']} {c['d']} Ad")
            continue
        lineas.append(f"{c['nombre']} {c['a']} {c['b']}{valor}")
    return "\n".join(lineas)


def redondear(expr):
    return expr.xreplace({n: sympy.Float(n, 4) for n in expr.atoms(sympy.Number) if not n.is_Integer or abs(n) > 9999})


def ideal(expr):
    for simbolo in expr.free_symbols:
        if simbolo.name == "Ad":
            expr = sympy.limit(expr, simbolo, sympy.oo)
    return expr


def complejo(z):
    z = complex(sympy.N(z))
    return [z.real, z.imag]


def analizar(datos):
    fuente = next(c for c in datos["componentes"] if c["nombre"] == datos["entrada"])
    salida = datos["salida"]
    entrada = (fuente["a"], fuente["b"])
    simbolica = Circuit(netlist(datos["componentes"], True)).transfer(*entrada, salida, "0")
    numerica = Circuit(netlist(datos["componentes"], False)).transfer(*entrada, salida, "0")
    h_simbolica = sympy.simplify(sympy.cancel(ideal(simbolica.sympy)))
    h_numerica = sympy.cancel(ideal(numerica.sympy))
    variable = next(iter(h_numerica.free_symbols), sympy.Symbol("s"))
    numerador, denominador = sympy.fraction(sympy.together(h_numerica))
    if denominador.has(variable):
        principal = sympy.Poly(denominador, variable).LC()
        numerador, denominador = sympy.expand(numerador / principal), sympy.expand(denominador / principal)
    polos = sympy.Poly(denominador, variable).nroots() if denominador.has(variable) else []
    ceros = sympy.Poly(numerador, variable).nroots() if numerador.has(variable) else []
    try:
        ganancia = float(sympy.limit(h_numerica, variable, 0))
    except (TypeError, ValueError):
        ganancia = None
    return {
        "h_simbolica": sympy.pretty(h_simbolica, use_unicode=True),
        "h_numerica": sympy.pretty(redondear(numerador) / redondear(denominador), use_unicode=True),
        "polos": [complejo(p) for p in polos],
        "ceros": [complejo(z) for z in ceros],
        "ganancia_dc": ganancia,
    }


if __name__ == "__main__":
    try:
        print(json.dumps(analizar(json.load(sys.stdin))))
    except Exception as e:
        print(json.dumps({"error": f"{type(e).__name__}: {e}"}))
