import sys
from collections import Counter
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))
from leer_circuito import leer

DOS_CIRCUITOS = {"resistencia": 3, "led": 1, "fuente": 2}
ESPERADO = {
    "dos_circuitos_camara.jpg": DOS_CIRCUITOS,
    "dos_circuitos_foto.jpg": DOS_CIRCUITOS,
    "pila_cinco_placas.jpg": {"resistencia": 1, "led": 1, "zener": 1, "fuente": 1},
    "switch_capacitor.jpg": {"interruptor": 1, "capacitor": 1, "resistencia": 1, "led": 1, "fuente": 1},
    "sintetico_pot.jpg": {"potenciometro": 1, "resistencia": 1, "fuente": 1},
    "sintetico_npn.jpg": {"transistor": 1, "resistencia": 2, "fuente": 1},
    "sintetico_npn_circulo.jpg": {"transistor": 1, "resistencia": 2, "fuente": 1},
    "sintetico_switch.jpg": {"interruptor": 1, "resistencia": 1, "fuente": 1},
    "zener_con_laptop.jpg": {"resistencia": 1, "led": 1, "zener": 1, "fuente": 1},
    "zener_led.jpg": {"resistencia": 1, "led": 1, "zener": 1, "fuente": 1},
    "rc_con_tierra.jpg": {"led": 2, "resistencia": 2, "fuente": 1, "capacitor": 1, "tierra": 1},
    "lc_bobina.jpg": {"fuente": 1, "electrolitico": 1, "inductor": 1, "resistencia": 1, "led": 1},
    "compuertas.jpg": {"entrada": 3, "and": 1, "or": 1, "not": 1, "sonda": 1},
}

if __name__ == "__main__":
    for foto in sorted((Path(__file__).parent / "pruebas").glob("*.jpg")):
        datos = leer(str(foto))
        cuenta = dict(Counter(c["tipo"] for c in datos["componentes"]))
        assert cuenta == ESPERADO[foto.name], f"{foto.name}: {cuenta}"
        print(f"ok {foto.name}: {cuenta}")
