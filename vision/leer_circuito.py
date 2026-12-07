import json
import sys

import cv2
import numpy as np


def iluminar(img):
    chica = cv2.resize(img, None, fx=0.25, fy=0.25, interpolation=cv2.INTER_AREA)
    papel = cv2.medianBlur(chica, 21)
    if float(np.percentile(papel.mean(axis=2), 90)) >= 140:
        return img
    papel = cv2.resize(papel, (img.shape[1], img.shape[0]), interpolation=cv2.INTER_LINEAR).astype(np.float32) + 1
    plano = np.clip(img.astype(np.float32) / papel * 180, 0, 255).astype(np.uint8)
    return cv2.medianBlur(plano, 3)


def hoja_de(img):
    hsv = cv2.cvtColor(img, cv2.COLOR_BGR2HSV)
    brillo = hsv[..., 2]
    claro = ((brillo > np.percentile(brillo, 97) * 0.8) & (hsv[..., 1] < 60)).astype(np.uint8) * 255
    claro = cv2.morphologyEx(claro, cv2.MORPH_CLOSE, np.ones((25, 25), np.uint8))
    n, etiquetas, stats, _ = cv2.connectedComponentsWithStats(claro, 8)
    if n < 2:
        return np.full(brillo.shape, 255, np.uint8)
    mayor = 1 + int(np.argmax(stats[1:, cv2.CC_STAT_AREA]))
    if stats[mayor, cv2.CC_STAT_AREA] < 0.2 * brillo.size:
        return np.full(brillo.shape, 255, np.uint8)
    contornos, _ = cv2.findContours((etiquetas == mayor).astype(np.uint8), cv2.RETR_EXTERNAL, cv2.CHAIN_APPROX_SIMPLE)
    hoja = np.zeros_like(brillo)
    cv2.drawContours(hoja, [cv2.convexHull(max(contornos, key=cv2.contourArea))], -1, 255, -1)
    return cv2.erode(hoja, np.ones((15, 15), np.uint8))


def tinta_de(img, umbral_fijo=None):
    hsv = cv2.cvtColor(img, cv2.COLOR_BGR2HSV)
    gris = cv2.cvtColor(img, cv2.COLOR_BGR2GRAY)
    fondo = cv2.medianBlur(gris, 31)
    oscuro = cv2.subtract(fondo, gris)
    umbral = umbral_fijo
    if umbral is None:
        valores = oscuro[oscuro > 15]
        umbral = 30
        if valores.size > 100:
            otsu, _ = cv2.threshold(valores.reshape(-1, 1), 0, 255, cv2.THRESH_BINARY + cv2.THRESH_OTSU)
            umbral = int(np.clip(otsu * 0.7, 30, 55))
    tinta = ((oscuro > umbral) & (hsv[..., 1] < 70)).astype(np.uint8) * 255
    n, etiquetas, stats, _ = cv2.connectedComponentsWithStats(tinta, 8)
    for i in range(1, n):
        if stats[i, cv2.CC_STAT_AREA] < 25:
            tinta[etiquetas == i] = 0
    return tinta


def solo_circuito(tinta, minimo):
    n, etiquetas, stats, _ = cv2.connectedComponentsWithStats(tinta, 8)
    alto, ancho = tinta.shape
    limpia = np.zeros_like(tinta)
    for i in range(1, n):
        x, y, w, h = stats[i, :4]
        en_borde = x <= 2 or y <= 2 or x + w >= ancho - 2 or y + h >= alto - 2
        if max(w, h) >= minimo and not en_borde:
            limpia[etiquetas == i] = 255
    return limpia


def rectos(tinta, largo):
    h = cv2.morphologyEx(tinta, cv2.MORPH_OPEN, cv2.getStructuringElement(cv2.MORPH_RECT, (largo, 1)))
    v = cv2.morphologyEx(tinta, cv2.MORPH_OPEN, cv2.getStructuringElement(cv2.MORPH_RECT, (1, largo)))
    return h | v


def nodos_de(rectas, minimo):
    unidas = cv2.dilate(rectas, np.ones((3, 3), np.uint8))
    n, etiquetas, stats, _ = cv2.connectedComponentsWithStats(unidas, 8)
    nodos = np.zeros_like(etiquetas)
    k = 0
    alto, ancho = rectas.shape
    for i in range(1, n):
        x, y, w, h = stats[i, :4]
        en_borde = x <= 2 or y <= 2 or x + w >= ancho - 2 or y + h >= alto - 2
        if max(w, h) >= minimo and not en_borde:
            k += 1
            nodos[etiquetas == i] = k
    return nodos, k


def tocados(mascara, nodos, radio=9):
    zona = cv2.dilate(mascara, np.ones((radio * 2 + 1, radio * 2 + 1), np.uint8)) > 0
    puntos = {}
    for nodo in np.unique(nodos[zona]):
        if nodo == 0:
            continue
        ys, xs = np.nonzero(zona & (nodos == nodo))
        puntos[int(nodo)] = np.array([xs.mean(), ys.mean()])
    return puntos


def cruces(pixeles, a, b):
    eje = b - a
    largo = np.linalg.norm(eje) + 1e-6
    u = eje / largo
    normal = np.array([-u[1], u[0]])
    rel = pixeles - a
    t = rel @ u
    s = rel @ normal
    orden = np.argsort(t)
    signos = np.sign(s[orden])
    signos = signos[np.abs(s[orden]) > 3]
    return int(np.sum(signos[1:] != signos[:-1])), t / largo, np.abs(s)


def jorobas(pixeles, a, b):
    largo = np.linalg.norm(b - a) + 1e-6
    u = (b - a) / largo
    normal = np.array([-u[1], u[0]])
    t = (pixeles - a) @ u
    s = (pixeles - a) @ normal
    cajas = [(t >= c) & (t < c + 3) for c in np.arange(0, largo, 3)]
    cajas = [k for k in cajas if np.any(k)]
    if len(cajas) < 12:
        return 0
    mejor = 0
    for perfil in (np.array([s[k].max() for k in cajas]), -np.array([s[k].min() for k in cajas])):
        bajo, alto = np.percentile(perfil, 10), np.percentile(perfil, 90)
        if alto - bajo < 4 or alto - bajo > 0.3 * largo:
            continue
        arriba = perfil > (bajo + alto) / 2
        mejor = max(mejor, int(np.count_nonzero(arriba[1:] & ~arriba[:-1])))
    return mejor


def tiene_hueco(tinta, blob):
    ys, xs = np.nonzero(blob)
    if len(xs) == 0:
        return False
    x0, x1 = max(xs.min() - 8, 0), xs.max() + 9
    y0, y1 = max(ys.min() - 8, 0), ys.max() + 9
    recorte = cv2.morphologyEx(tinta[y0:y1, x0:x1], cv2.MORPH_CLOSE, np.ones((3, 3), np.uint8))
    contornos, jerarquia = cv2.findContours(recorte, cv2.RETR_CCOMP, cv2.CHAIN_APPROX_SIMPLE)
    if jerarquia is None:
        return False
    return any(j[3] >= 0 and cv2.contourArea(c) > 60 for c, j in zip(contornos, jerarquia[0]))


def forma(pix):
    rel = pix - pix.mean(0)
    w, v = np.linalg.eigh(np.cov(rel.T) + np.eye(2) * 1e-3)
    return np.sqrt(w[1] / w[0]), v[:, 1], 4 * np.sqrt(w[1])


def flechas(suelto, centro, eje, largo):
    n, etiquetas, stats, centros = cv2.connectedComponentsWithStats(suelto, 8)
    alcance = max(1.3 * largo, 60)
    hay = 0
    for i in range(1, n):
        if stats[i, cv2.CC_STAT_AREA] < 40 or np.linalg.norm(centros[i] - centro) > alcance:
            continue
        ys, xs = np.nonzero(etiquetas == i)
        alargado, direccion, _ = forma(np.stack([xs, ys], 1).astype(float))
        angulo = np.degrees(np.arccos(min(abs(direccion @ eje), 1.0)))
        if alargado >= 2.3 and 25 <= angulo <= 65:
            hay += 1
    return hay > 0


def ganchos(sueltos, catodo, pc, eje, ancho):
    normal = np.array([-eje[1], eje[0]])
    for nodo, blob in sueltos:
        if nodo != catodo:
            continue
        ys, xs = np.nonzero(blob)
        if max(np.ptp(xs), np.ptp(ys)) > 1.3 * ancho:
            continue
        rel = np.array([xs.mean(), ys.mean()]) - pc
        if abs(rel @ eje) < 0.7 * ancho and 0.35 * ancho <= abs(rel @ normal) <= 1.6 * ancho:
            return True
    return False


def interruptores(sueltos, nodos, unidos):
    hallados = []
    for nodo, blob in sueltos:
        ys, xs = np.nonzero(blob)
        if len(xs) < 40:
            continue
        pix = np.stack([xs, ys], 1).astype(float)
        alargado, direccion, largo = forma(pix)
        angulo = np.degrees(np.arctan2(abs(direccion[1]), abs(direccion[0])))
        if alargado < 3 or largo < 25 or not 15 <= angulo <= 75:
            continue
        pa = tocados(blob, nodos)[nodo]
        punta = pix[np.argmax(np.linalg.norm(pix - pa, axis=1))]
        ys, xs = np.nonzero((nodos > 0) & (nodos != nodo))
        if len(xs) == 0:
            continue
        otros = np.stack([xs, ys], 1).astype(float)
        d = np.linalg.norm(otros - punta, axis=1)
        k = int(np.argmin(d))
        otro = int(nodos[ys[k], xs[k]])
        if d[k] > max(25, 0.8 * largo) or (nodo, otro) in unidos or (otro, nodo) in unidos:
            continue
        hallados.append({"tipo": "interruptor", "a": int(nodo), "b": otro, "pa": pa.tolist(), "pb": otros[k].tolist()})
        unidos.add((nodo, otro))
    return hallados


def palancas(crudo, tinta, nodos, unidos):
    chicos = cv2.subtract(crudo, cv2.dilate(tinta, np.ones((3, 3), np.uint8)))
    n, etiquetas, stats, _ = cv2.connectedComponentsWithStats(chicos, 8)
    ys, xs = np.nonzero(nodos)
    todos = np.stack([xs, ys], 1).astype(float)
    hallados = []
    for i in range(1, n):
        if stats[i, cv2.CC_STAT_AREA] < 60 or max(stats[i, 2:4]) < 30:
            continue
        py, px = np.nonzero(etiquetas == i)
        pix = np.stack([px, py], 1).astype(float)
        alargado, direccion, largo = forma(pix)
        if alargado < 2:
            continue
        t = (pix - pix.mean(0)) @ direccion
        puntas = []
        for punta in (pix[np.argmin(t)], pix[np.argmax(t)]):
            d = np.linalg.norm(todos - punta, axis=1)
            k = int(np.argmin(d))
            puntas.append((d[k], int(nodos[int(todos[k, 1]), int(todos[k, 0])]), todos[k]))
        (da, a, pa), (db, b, pb) = puntas
        if max(da, db) > max(30, 0.5 * largo) or a == b or (a, b) in unidos or (b, a) in unidos:
            continue
        hallados.append({"tipo": "interruptor", "a": a, "b": b, "pa": pa.tolist(), "pb": pb.tolist()})
        unidos.add((a, b))
    return hallados


def anillo_en(imagen, x, y, r, n=72):
    alto, ancho = imagen.shape
    angulos = np.linspace(0, 2 * np.pi, n, endpoint=False)
    xs = np.clip((x + r * np.cos(angulos)).astype(int), 0, ancho - 1)
    ys = np.clip((y + r * np.sin(angulos)).astype(int), 0, alto - 1)
    return imagen[ys, xs] > 0, angulos


def circulos_de(tinta):
    hallados = cv2.HoughCircles(cv2.GaussianBlur(tinta, (5, 5), 0), cv2.HOUGH_GRADIENT, dp=1.5, minDist=60,
                                param1=100, param2=30, minRadius=20, maxRadius=90)
    if hallados is None:
        return
    for x, y, r in hallados[0]:
        yield max(((x + dx, y + dy, r + dr) for dx in range(-3, 4) for dy in range(-3, 4) for dr in range(-4, 5)),
                  key=lambda c: anillo_en(tinta, *c)[0].mean())


def lleno(imagen, x, y, r):
    return anillo_en(imagen, x, y, r)[0].mean()


def pixeles_por_nodo(nodos, total):
    pixeles = {}
    for k in range(1, total + 1):
        ys, xs = np.nonzero(nodos == k)
        pixeles[k] = np.stack([xs, ys], 1).astype(float)
    return pixeles


def par_mas_cercano(pixeles, a, b):
    if len(pixeles[a]) == 0 or len(pixeles[b]) == 0:
        return None
    pa, pb = pixeles[a][::3], pixeles[b][::3]
    d = np.linalg.norm(pa[:, None, :] - pb[None, :, :], axis=2)
    i, j = np.unravel_index(np.argmin(d), d.shape)
    return pa[i], pb[j], d[i, j]


def eje_entre(pa, pb, d):
    eje = (pb - pa) / (d + 1e-6)
    eje = np.array([1.0, 0.0]) if abs(eje[0]) > abs(eje[1]) else np.array([0.0, 1.0])
    return eje, 1.0 if (pb - pa) @ eje > 0 else -1.0


def salidas(tinta, x, y, r):
    marca, angulos = anillo_en(tinta, x, y, r + 9)
    if marca.all() or not marca.any():
        return []
    inicio = int(np.argmin(marca))
    marca, angulos = np.roll(marca, -inicio), np.roll(angulos, -inicio)
    tramos, actual = [], []
    for m, a in zip(marca, angulos):
        if m:
            actual.append(a)
        elif actual:
            tramos.append(actual)
            actual = []
    if actual:
        tramos.append(actual)
    return [float(np.angle(np.mean(np.exp(1j * np.array(t))))) for t in tramos if len(t) <= 12]


def punta_de(hueco, x, y, w, h):
    mascara = np.zeros((h + 2, w + 2), np.uint8)
    cv2.drawContours(mascara, [hueco - [x - 1, y - 1]], -1, 255, -1)
    columna = mascara[:, min(w, int(w * 0.88)) + 1]
    return np.count_nonzero(columna) / max(h, 1)


def digito_en(tinta, hueco, x, y, w, h):
    mascara = np.zeros(tinta.shape, np.uint8)
    cv2.drawContours(mascara, [cv2.convexHull(hueco)], -1, 255, -1)
    mascara = cv2.erode(mascara, np.ones((9, 9), np.uint8))
    dentro = cv2.bitwise_and(tinta, mascara)
    n, _, stats, _ = cv2.connectedComponentsWithStats(dentro)
    trozos = sorted((s for s in stats[1:] if s[4] > 15), key=lambda s: -s[4])
    if not trozos or (len(trozos) > 1 and trozos[1][4] > 0.4 * trozos[0][4]):
        return None
    dx, dy, dw, dh, _ = trozos[0]
    if not (0.3 * h <= dh <= 0.9 * h) or dw > 1.1 * dh:
        return None
    centro = dentro[dy + int(dh * 0.35):dy + int(dh * 0.65), dx + int(dw * 0.35):dx + int(dw * 0.65)]
    return "0" if centro.size and np.count_nonzero(centro) < 0.12 * centro.size else "1"


def vacio(tinta, hueco):
    mascara = np.zeros(tinta.shape, np.uint8)
    cv2.drawContours(mascara, [cv2.convexHull(hueco)], -1, 255, -1)
    mascara = cv2.erode(mascara, np.ones((9, 9), np.uint8))
    dentro = cv2.bitwise_and(tinta, mascara)
    if np.count_nonzero(dentro) < 0.01 * max(np.count_nonzero(mascara), 1):
        return True
    _, _, w, h = cv2.boundingRect(hueco)
    n, _, stats, _ = cv2.connectedComponentsWithStats(dentro)
    trozos = [s for s in stats[1:] if s[4] > 15]
    return len(trozos) == 1 and trozos[0][2] > 0.6 * w and trozos[0][3] < 0.3 * h


def electrolitico(tinta, x, y, w, h, trazo):
    cx = x + w / 2
    tira = lambda y0, y1, ancho: tinta[max(int(y0), 0):max(int(y1), 0), max(int(cx - ancho), 0):int(cx + ancho)]
    arriba = tira(y - 6 * trazo, y - 2.5 * trazo, 1.5 * trazo).any()
    abajo = tira(y + h + 2.5 * trazo, y + h + 6 * trazo, 1.5 * trazo).any()
    if arriba == abajo:
        return None
    signo = 1 if arriba else -1
    borde = y + h if arriba else y
    filas = []
    for k in range(int(1.5 * trazo), int(1.6 * h + 4 * trazo)):
        fila = int(borde + signo * k)
        if not 0 <= fila < tinta.shape[0]:
            break
        tinta_fila = np.nonzero(tinta[fila, max(int(x - 0.2 * w), 0):int(x + 1.2 * w)])[0]
        filas.append((fila, int(np.ptp(tinta_fila)) if len(tinta_fila) > 1 else 0))
    anchas = [f for f, ancho in filas if ancho > 0.5 * w]
    if not anchas:
        return None
    fin = max(anchas) if signo > 0 else min(anchas)
    mas = (cx, y - 2 * trazo - 4) if arriba else (cx, y + h + 2 * trazo + 4)
    menos = (cx, fin + signo * (2 * trazo + 6))
    caja = (x - 2 * trazo, min(y, fin) - 2 * trazo, x + w + 2 * trazo, max(y + h, fin) + 2 * trazo)
    return [mas, menos], caja


def cables_a_los_lados(tinta, x, y, w, h, trazo):
    franja = lambda x0, x1: tinta[int(y - 0.2 * h):int(y + 1.2 * h), max(int(x0), 0):max(int(x1), 0)]
    izquierda = franja(x - 6 * trazo, x - 2.5 * trazo)
    derecha = franja(x + w + 2.5 * trazo, x + w + 6 * trazo)
    return izquierda.size > 0 and derecha.size > 0 and izquierda.any() and derecha.any()


def alto_en_columna(mascara, x0, x1):
    franja = mascara[:, max(0, int(x0)):max(int(x0) + 1, int(x1))]
    filas = np.nonzero(franja.any(axis=1))[0]
    return 0 if len(filas) == 0 else filas[-1] - filas[0] + 1


def compuertas(tinta, crudo):
    trazo = max(grosor(tinta), 2.0)
    contornos, jer = cv2.findContours(tinta, cv2.RETR_CCOMP, cv2.CHAIN_APPROX_SIMPLE)
    hallados = []
    if jer is None:
        return hallados
    cerca = cv2.dilate(tinta, np.ones((5, 5), np.uint8))
    redondos = [(cx, cy0, r0) for cx, cy0, r0 in circulos_de(tinta.copy()) if lleno(cerca, cx, cy0, r0) >= 0.85]
    cajas = [cv2.boundingRect(c) for c, j in zip(contornos, jer[0]) if j[3] >= 0]
    for k, hueco in enumerate(contornos):
        if jer[0][k][3] < 0:
            continue
        area = cv2.contourArea(hueco)
        x, y, w, h = cv2.boundingRect(hueco)
        if area < 60 * trazo * trazo or min(w, h) < 5 * trazo or max(w, h) < 9 * trazo or max(w, h) > 90 * trazo:
            continue
        casco = cv2.contourArea(cv2.convexHull(hueco))
        solidez = area / max(casco, 1)
        rect = area / (w * h)
        cubre = casco / (w * h)
        vertices = len(cv2.approxPolyDP(hueco, 0.04 * cv2.arcLength(hueco, True), True))
        punta = punta_de(hueco, x, y, w, h)
        cy = y + h / 2
        if any(np.hypot(x + w / 2 - cx, cy - cy0) < r0 for cx, cy0, r0 in redondos):
            continue
        fuera = 2 * trazo + 4
        relleno = np.zeros((h + 2, w + 2), np.uint8)
        cv2.drawContours(relleno, [hueco - [x - 1, y - 1]], -1, 255, -1)
        plano_izquierdo = np.count_nonzero(relleno[:, int(w * 0.1) + 1]) > 0.7 * h
        if vertices == 3 and solidez > 0.9 and rect < 0.7 and h >= 10 * trazo and plano_izquierdo and punta < 0.35:
            zona = tinta[int(y - 0.2 * h):int(y + 1.2 * h), int(x + w - trazo):int(x + w + 0.3 * h)]
            if alto_en_columna(zona, 0, zona.shape[1]) > 0.6 * h:
                continue
            tipo, puntas = "not", [(x - fuera, cy), (x + w + fuera + 0.25 * h, cy)]
        elif cubre > 0.8 and 1.8 < w / h < 4.5 and h < 30 * trazo and vacio(crudo, hueco) and cables_a_los_lados(tinta, x, y, w, h, trazo):
            tipo, puntas = "fusible", [(x - fuera, cy), (x + w + fuera, cy)]
        elif cubre > 0.8 and 1.8 < max(w / h, h / w) < 4.5 and max(w, h) < 40 * trazo and vacio(crudo, hueco) and (
            (w > h and electrolitico(tinta, x, y, w, h, trazo)) or (h > w and electrolitico(tinta.T, y, x, h, w, trazo))
        ):
            if w > h:
                puntas, caja = electrolitico(tinta, x, y, w, h, trazo)
            else:
                puntas, caja = electrolitico(tinta.T, y, x, h, w, trazo)
                puntas = [(py, px) for px, py in puntas]
                caja = (caja[1], caja[0], caja[3], caja[2])
            gemela = any(
                (x2, y2) != (x, y) and abs(w2 - w) < 0.3 * w and abs(h2 - h) < 0.3 * h and abs(x2 - x) + abs(y2 - y) < 3 * max(w, h)
                for x2, y2, w2, h2 in cajas
            )
            if gemela and sum(puntas[0]) > sum(puntas[1]):
                puntas = puntas[::-1]
            tinta[max(int(caja[1]), 0):int(caja[3]), max(int(caja[0]), 0):int(caja[2])] = 0
            hallados.append(("electrolitico", [np.array(q) for q in puntas], max(0.5 * max(w, h), 8 * trazo), None))
            continue
        elif cubre > 0.85 and 1.25 < w / h < 2.6 and h < 30 * trazo:
            valor = digito_en(crudo, hueco, x, y, w, h)
            if valor is None:
                continue
            tipo, puntas = "entrada", [(x + w + fuera, cy), (x - fuera, cy)]
        elif solidez > 0.93 and rect > 0.78 and 0.7 < w / h < 1.4 and punta > 0.45 and plano_izquierdo and min(w, h) >= 9 * trazo:
            tipo, puntas = "and", [(x - fuera, y + 0.25 * h), (x - fuera, y + 0.75 * h), (x + w + fuera, cy)]
        elif solidez < 0.92 and 0.5 < rect < 0.8 and punta < 0.45 and 0.8 < w / h < 1.6 and h >= 22 * trazo:
            tipo, puntas = "or", [(x - fuera + 0.2 * w, y + 0.25 * h), (x - fuera + 0.2 * w, y + 0.75 * h), (x + w + fuera, cy)]
        else:
            continue
        if tipo == "and":
            derecha = tinta[int(cy - 0.15 * h):int(cy + 0.15 * h), int(x + w + 2 * trazo):int(x + w + 0.35 * h)]
            cs, j2 = cv2.findContours(derecha.copy(), cv2.RETR_CCOMP, cv2.CHAIN_APPROX_SIMPLE)
            if j2 is not None and any(jj[3] >= 0 for jj in j2[0]):
                tipo = "nand"
        borrar = np.zeros(tinta.shape, np.uint8)
        cv2.drawContours(borrar, [hueco], -1, 255, -1)
        borrar = cv2.dilate(borrar, np.ones((int(4 * trazo) | 1, int(4 * trazo) | 1), np.uint8))
        if tipo in ("not", "nand"):
            cv2.circle(borrar, (int(x + w + 0.15 * h), int(cy)), int(0.18 * h + 2 * trazo), 255, -1)
        tinta[borrar > 0] = 0
        hallados.append((tipo, [np.array(p) for p in puntas], max(0.3 * h, 8 * trazo), valor if tipo == "entrada" else None))
    return hallados


def conectar_compuertas(compuertas, nodos):
    ys, xs = np.nonzero(nodos)
    if len(xs) == 0:
        return []
    todos = np.stack([xs, ys], 1).astype(float)
    cerca = lambda punta, alcance: (lambda d: (int(nodos[ys[int(np.argmin(d))], xs[int(np.argmin(d))]]), todos[int(np.argmin(d))]) if d.min() <= alcance else None)(np.linalg.norm(todos - punta, axis=1))
    hallados = []
    for tipo, puntas, alcance, valor in compuertas:
        if tipo == "entrada":
            salida, llegada = cerca(puntas[0], alcance), cerca(puntas[1], alcance)
            if salida is not None:
                n, p = salida
                hallados.append({"tipo": "entrada", "a": n, "b": n, "pa": p.tolist(), "pb": p.tolist(), "valor": valor})
            elif llegada is not None:
                n, p = llegada
                hallados.append({"tipo": "sonda", "a": n, "b": n, "pa": p.tolist(), "pb": p.tolist()})
            continue
        patas = [cerca(p, alcance if tipo != "fusible" else alcance * 0.5) for p in puntas]
        if any(x is None for x in patas) or patas[-1][0] in [x[0] for x in patas[:-1]]:
            continue
        c = {"tipo": tipo}
        for llave, (n, p) in zip(("a", "b", "c"), patas):
            c[llave] = n
            c["p" + llave] = p.tolist()
        hallados.append(c)
    return hallados


def diagonales(tinta, x, y, r):
    gordo = cv2.dilate(tinta, np.ones((5, 5), np.uint8))
    marca, _ = anillo_en(gordo, x, y, 0.45 * r)
    cruces = int(np.count_nonzero(marca & ~np.roll(marca, 1)))
    alto, ancho = tinta.shape
    centro = gordo[max(int(y - 0.15 * r), 0):min(int(y + 0.15 * r) + 1, alto), max(int(x - 0.15 * r), 0):min(int(x + 0.15 * r) + 1, ancho)]
    return 1.0 if cruces == 4 and centro.any() else 0.0


def contenido(crudo, x, y, r):
    mascara = np.zeros(crudo.shape, np.uint8)
    cv2.circle(mascara, (int(x), int(y)), max(int(0.6 * r), 1), 255, -1)
    return np.count_nonzero(cv2.bitwise_and(crudo, mascara)) / max(np.count_nonzero(mascara), 1)


def senoidales(tinta, crudo=None):
    halladas = []
    cerca = cv2.dilate(tinta, np.ones((5, 5), np.uint8))
    for x, y, r in circulos_de(tinta):
        anillo = lleno(cerca, x, y, r)
        foco = anillo >= 0.5 and diagonales(tinta, x, y, r) > 0.75
        con_algo = crudo is not None and contenido(crudo, x, y, r) > 0.03
        if anillo < 0.85 and not foco and not (anillo >= 0.5 and con_algo):
            continue
        lados = salidas(tinta, x, y, r)
        pares = [(a, b) for k, a in enumerate(lados) for b in lados[k + 1:] if abs(np.angle(np.exp(1j * (a - b)))) >= np.radians(150)]
        if foco and pares:
            lados = list(pares[0])
        elif len(lados) != 2 or not pares:
            continue
        cv2.circle(tinta, (int(round(x)), int(round(y))), int(round(r + 6)), 0, -1)
        puntas = [np.array([x + (r + 12) * np.cos(a), y + (r + 12) * np.sin(a)]) for a in lados]
        halladas.append(("foco" if foco else "senoidal", puntas, r + 12))
    return halladas


def bobinas(tinta):
    contornos, jerarquia = cv2.findContours(tinta, cv2.RETR_CCOMP, cv2.CHAIN_APPROX_SIMPLE)
    if jerarquia is None:
        return []
    huecos_ = []
    for c, j in zip(contornos, jerarquia[0]):
        area = cv2.contourArea(c)
        if j[3] >= 0 and 15 <= area <= 900:
            x, y, w, h = cv2.boundingRect(c)
            huecos_.append((x + w / 2, y + h / 2, max(w, h)))
    halladas = []
    usados = set()
    for i, (x, y, t) in enumerate(huecos_):
        if i in usados:
            continue
        for eje in (0, 1):
            fila = [i]
            for j, (x2, y2, t2) in enumerate(huecos_):
                if j == i or j in usados:
                    continue
                cruzado = abs((y2 - y) if eje == 0 else (x2 - x))
                if cruzado < 0.6 * max(t, t2) and 0.4 < t2 / t < 2.5:
                    fila.append(j)
            if len(fila) < 3:
                continue
            fila.sort(key=lambda k: huecos_[k][eje])
            posiciones = [huecos_[k][eje] for k in fila]
            pasos = np.diff(posiciones)
            if pasos.max() > 3 * np.median([huecos_[k][2] for k in fila]):
                continue
            usados.update(fila)
            xs = [huecos_[k][0] for k in fila]
            ys = [huecos_[k][1] for k in fila]
            medio = max(huecos_[k][2] for k in fila)
            x0, x1, y0, y1 = min(xs) - medio, max(xs) + medio, min(ys) - medio, max(ys) + medio
            cv2.rectangle(tinta, (int(x0), int(y0)), (int(x1), int(y1)), 0, -1)
            if eje == 0:
                y = (y0 + y1) / 2
                puntas = [np.array([x0 - 6, y1]), np.array([x1 + 6, y1])]
            else:
                x = (x0 + x1) / 2
                puntas = [np.array([x1, y0 - 6]), np.array([x1, y1 + 6])]
            halladas.append(("inductor", puntas, medio * 2.5))
            break
    return halladas


def conectar_especiales(especiales, nodos):
    ys, xs = np.nonzero(nodos)
    if len(xs) == 0:
        return []
    todos = np.stack([xs, ys], 1).astype(float)
    hallados = []
    for tipo, puntas, alcance in especiales:
        extremos = []
        for punta in puntas:
            d = np.linalg.norm(todos - punta, axis=1)
            k = int(np.argmin(d))
            if d[k] > alcance:
                break
            extremos.append((int(nodos[ys[k], xs[k]]), todos[k]))
        if len(extremos) == 2 and extremos[0][0] != extremos[1][0]:
            (a, pa), (b, pb) = extremos
            hallados.append({"tipo": tipo, "a": a, "b": b, "pa": pa.tolist(), "pb": pb.tolist()})
    return hallados


def sin_circulos(resto, tinta):
    resto = resto.copy()
    cerca = cv2.dilate(tinta, np.ones((5, 5), np.uint8))
    for x, y, r in circulos_de(tinta):
        if lleno(cerca, x, y, r) >= 0.9 and lleno(tinta, x, y, r + 9) <= 0.2 and lleno(tinta, x, y, r - 9) <= 0.25:
            cv2.circle(resto, (int(round(x)), int(round(y))), int(round(r)), 0, 7)
    return resto


def simbolos(resto, nodos, tinta, crudo):
    unidos = cv2.dilate(resto, np.ones((7, 7), np.uint8))
    n, etiquetas, _, _ = cv2.connectedComponentsWithStats(unidos, 8)
    grupos = {}
    sueltos = []
    for i in range(1, n):
        blob = ((etiquetas == i) & (resto > 0)).astype(np.uint8) * 255
        toca = tocados(blob, nodos)
        if len(toca) == 1:
            sueltos.append((next(iter(toca)), blob))
        if len(toca) not in (2, 3):
            continue
        par = tuple(sorted(toca))
        lista = grupos.setdefault(par, [])
        cerca = cv2.dilate(blob, np.ones((31, 31), np.uint8)) > 0
        for k, otro in enumerate(lista):
            if np.any(cerca & (otro > 0)):
                lista[k] = otro | blob
                break
        else:
            lista.append(blob)
    suelto = cv2.subtract(crudo, cv2.dilate(tinta, np.ones((5, 5), np.uint8)))
    hallados = []
    for par, lista in grupos.items():
        if len(par) == 3:
            for blob in lista:
                hallados.append(de_tres(blob, tocados(blob, nodos)))
            continue
        na, nb = par
        for blob in lista:
            toca = tocados(blob, nodos)
            pa, pb = toca[na], toca[nb]
            ys, xs = np.nonzero(blob)
            pix = np.stack([xs, ys], 1).astype(float)
            vueltas, t, s = cruces(pix, pa, pb)
            if len(pix) < 60 or np.linalg.norm(pb - pa) < 15:
                continue
            if vueltas <= 1 and jorobas(pix, pa, pb) >= 4:
                hallados.append({"tipo": "inductor", "a": int(na), "b": int(nb), "pa": pa.tolist(), "pb": pb.tolist()})
                continue
            if s.max() < 8 or (vueltas <= 1 and not tiene_hueco(tinta, blob) and s.max() < 0.25 * np.linalg.norm(pb - pa)):
                hallados.append({"tipo": "rectas", "a": int(na), "b": int(nb), "pa": pa.tolist(), "pb": pb.tolist(), "pixeles": int(len(pix))})
                continue
            if len(pix) < 6 * np.linalg.norm(pb - pa) and not tiene_hueco(tinta, blob):
                hallados.append({"tipo": "resistencia", "a": int(na), "b": int(nb), "pa": pa.tolist(), "pb": pb.tolist(), "pixeles": int(len(pix)), "dudosa": True})
                continue
            a, b = na, nb
            if not tiene_hueco(tinta, blob):
                tipo = "resistencia"
            else:
                cerca_a = s[t < 0.35].mean() if np.any(t < 0.35) else 0
                cerca_b = s[t > 0.65].mean() if np.any(t > 0.65) else 0
                if cerca_b > cerca_a:
                    a, pa, b, pb = b, pb, a, pa
                largo = np.linalg.norm(pb - pa)
                eje = (pb - pa) / largo
                if flechas(suelto, (pa + pb) / 2, eje, largo):
                    tipo = "led"
                elif ganchos(sueltos, b, pb, eje, max(s.max(), 10)):
                    tipo = "zener"
                else:
                    tipo = "diodo"
            hallados.append({"tipo": tipo, "a": int(a), "b": int(b), "pa": pa.tolist(), "pb": pb.tolist()})
    rayas = [h for h in hallados if h["tipo"] == "rectas" or h.get("dudosa")]
    transistores = transistores_abiertos(rayas)
    hallados = [h for h in hallados if h["tipo"] != "rectas" and not h.get("usada")]
    for h in hallados:
        h.pop("dudosa", None)
        h.pop("pixeles", None)
    return hallados + transistores, sueltos


def lejos_de_la_linea(p, a, b):
    u = (b - a) / (np.linalg.norm(b - a) + 1e-6)
    r = p - a
    return abs(r[0] * u[1] - r[1] * u[0])


def emisor_primero(blob, pc, pe):
    ys, xs = np.nonzero(blob)
    pix = np.stack([xs, ys], 1).astype(float)
    radio = 0.35 * np.linalg.norm(pe - pc)
    return np.sum(np.linalg.norm(pix - pe, axis=1) < radio) >= np.sum(np.linalg.norm(pix - pc, axis=1) < radio)


def de_tres(blob, toca):
    nodos_ = list(toca)
    a, b = max(((x, y) for x in nodos_ for y in nodos_ if x < y), key=lambda par: np.linalg.norm(toca[par[0]] - toca[par[1]]))
    base = next(m for m in nodos_ if m not in (a, b))
    ys, xs = np.nonzero(blob)
    vueltas, _, _ = cruces(np.stack([xs, ys], 1).astype(float), toca[a], toca[b])
    if vueltas >= 4:
        return {"tipo": "potenciometro", "a": int(a), "b": int(b), "c": int(base),
                "pa": toca[a].tolist(), "pb": toca[b].tolist(), "pc": toca[base].tolist()}
    if not emisor_primero(blob, toca[a], toca[b]):
        a, b = b, a
    return {"tipo": "transistor", "a": int(base), "b": int(a), "c": int(b),
            "pa": toca[base].tolist(), "pb": toca[a].tolist(), "pc": toca[b].tolist()}


def transistores_abiertos(rayas):
    hallados = []
    usadas = set()
    for i, x in enumerate(rayas):
        for j, y in enumerate(rayas):
            if j <= i or i in usadas or j in usadas:
                continue
            comun = {x["a"], x["b"]} & {y["a"], y["b"]}
            if len(comun) != 1 or (x.get("dudosa") and y.get("dudosa")):
                continue
            base = comun.pop()
            punta = lambda r: (r["b"], np.array(r["pb"])) if r["a"] == base else (r["a"], np.array(r["pa"]))
            pie = lambda r: np.array(r["pa"]) if r["a"] == base else np.array(r["pb"])
            (nc, pc), (ne, pe) = punta(x), punta(y)
            if np.linalg.norm(pie(x) - pie(y)) > 0.8 * np.linalg.norm(pc - pe):
                continue
            if x["pixeles"] > y["pixeles"]:
                nc, pc, ne, pe = ne, pe, nc, pc
            pb_ = (pie(x) + pie(y)) / 2
            hallados.append({"tipo": "transistor", "a": int(base), "b": int(nc), "c": int(ne),
                             "pa": pb_.tolist(), "pb": pc.tolist(), "pc": pe.tolist()})
            usadas |= {i, j}
            x["usada"] = y["usada"] = True
    return hallados


def potenciometros(componentes, nodos):
    usados = {n for c in componentes for n in (c["a"], c["b"], c.get("c", -1))}
    for c in componentes:
        if c["tipo"] != "resistencia":
            continue
        pa, pb = np.array(c["pa"]), np.array(c["pb"])
        largo = np.linalg.norm(pb - pa)
        centro = (pa + pb) / 2
        for k in np.unique(nodos):
            if k == 0 or k in (c["a"], c["b"]):
                continue
            ys, xs = np.nonzero(nodos == k)
            pix = np.stack([xs, ys], 1).astype(float)
            d = np.linalg.norm(pix - centro, axis=1)
            m = int(np.argmin(d))
            if d[m] < 0.45 * largo and lejos_de_la_linea(pix[m], pa, pb) > 0.15 * largo:
                c.update({"tipo": "potenciometro", "c": int(k), "pc": pix[m].tolist()})
                break
    return componentes


def unir_partidos(componentes, nodos, separacion=25):
    def chico(k):
        ys, xs = np.nonzero(nodos == k)
        return len(xs) > 0 and max(np.ptp(xs), np.ptp(ys)) < 60

    cambio = True
    while cambio:
        cambio = False
        for x in componentes:
            for y in componentes:
                if x is y or x["tipo"] != "resistencia" or y["tipo"] != "resistencia":
                    continue
                extremos_x = {x["a"]: x["pa"], x["b"]: x["pb"]}
                extremos_y = {y["a"]: y["pa"], y["b"]: y["pb"]}
                compartido = set(extremos_x) & set(extremos_y)
                if len(compartido) != 1:
                    continue
                k = compartido.pop()
                solo_ellos = sum(k in (c["a"], c["b"]) for c in componentes) == 2
                cerca = np.linalg.norm(np.array(extremos_x[k]) - np.array(extremos_y[k])) < separacion
                if not cerca and not (solo_ellos and chico(k)):
                    continue
                libres = [(n, p) for n, p in list(extremos_x.items()) + list(extremos_y.items()) if n != k]
                (x["a"], x["pa"]), (x["b"], x["pb"]) = libres
                componentes.remove(y)
                cambio = True
                break
            if cambio:
                break
    return componentes


def placa(nodos, nodo, centro, eje, radio):
    ys, xs = np.nonzero(nodos == nodo)
    pix = np.stack([xs, ys], 1).astype(float)
    rel = pix - centro
    normal = np.array([-eje[1], eje[0]])
    cerca = (np.abs(rel @ eje) < radio * 0.6) & (np.abs(rel @ normal) < radio * 2.5)
    if not np.any(cerca):
        return 0.0
    s = rel[cerca] @ normal
    return float(s.max() - s.min())


def guia(nodos, nodo, centro, eje, hacia):
    ys, xs = np.nonzero(nodos == nodo)
    rel = np.stack([xs, ys], 1).astype(float) - centro
    normal = np.array([-eje[1], eje[0]])
    t = rel @ eje * hacia
    banda = (np.abs(rel @ normal) < 7) & (t > 0)
    return float(t[banda].max()) if np.any(banda) else 0.0


def placa_suelta(crudo, nodos, centro, eje, gap, ancho):
    ys, xs = np.nonzero((crudo > 0) & (nodos == 0))
    rel = np.stack([xs, ys], 1).astype(float) - centro
    normal = np.array([-eje[1], eje[0]])
    t, s = rel @ eje, rel @ normal
    dentro = (np.abs(t) < gap * 0.35) & (np.abs(s) < ancho / 2)
    if not np.any(dentro) or np.ptp(s[dentro]) < 8:
        return None
    return float(t[dentro].mean())


def huecos(nodos, total, componentes, separacion, crudo):
    ocupados = []
    for c in componentes:
        puntos = [np.array(c[k]) for k in ("pa", "pb", "pc") if k in c]
        medio = np.mean(puntos, axis=0)
        ocupados.append((medio, max(np.linalg.norm(q - medio) for q in puntos) + 10))
    hallados = []
    pixeles = pixeles_por_nodo(nodos, total)
    for a in range(1, total + 1):
        for b in range(a + 1, total + 1):
            par = par_mas_cercano(pixeles, a, b)
            if par is None or par[2] > separacion * 2.5:
                continue
            pa_i, pb_j, dij = par
            centro = (pa_i + pb_j) / 2
            if any(np.linalg.norm(centro - m) < r for m, r in ocupados):
                continue
            eje, sentido = eje_entre(pa_i, pb_j, dij)
            if guia(nodos, a, centro, eje, -sentido) < 20 or guia(nodos, b, centro, eje, sentido) < 20:
                continue
            la = placa(nodos, a, centro, eje, max(separacion, dij))
            lb = placa(nodos, b, centro, eje, max(separacion, dij))
            if max(la, lb) < 15:
                continue
            medio = placa_suelta(crudo, cv2.dilate(nodos.astype(np.uint8), np.ones((5, 5), np.uint8)), centro, eje, dij, max(la, lb))
            if dij > separacion and medio is None:
                continue
            if medio is not None and abs(la - lb) / max(la, lb) <= 0.2:
                la, lb = (2, 1) if medio * sentido < 0 else (1, 2)
            if max(la, lb) / max(min(la, lb), 1) > 1.25 or medio is not None:
                tipo = "fuente"
                if lb > la:
                    a, b, pa_, pb_ = b, a, pb_j, pa_i
                else:
                    pa_, pb_ = pa_i, pb_j
            else:
                tipo = "capacitor"
                pa_, pb_ = pa_i, pb_j
            hallados.append({"tipo": tipo, "a": a, "b": b, "pa": list(map(float, pa_)), "pb": list(map(float, pb_))})
    return hallados


def grosor(tinta):
    d = cv2.distanceTransform((tinta > 0).astype(np.uint8), cv2.DIST_L2, 3)
    picos = d[(d > 0) & (d >= cv2.dilate(d, np.ones((3, 3), np.uint8)))]
    return 2 * float(np.median(picos)) if picos.size else 2.0


def limpiar(componentes, nodos, chico=60):
    tam = {}
    for k in np.unique(nodos):
        if k == 0:
            continue
        ys, xs = np.nonzero(nodos == k)
        tam[int(k)] = max(xs.max() - xs.min(), ys.max() - ys.min())
    cambio = True
    while cambio:
        cambio = False
        uso = {}
        for c in componentes:
            for n in {c["a"], c["b"], c.get("c", c["a"])}:
                uso.setdefault(n, []).append(c)
        for n, lista in uso.items():
            if tam.get(n, 0) >= chico * 1.7:
                continue
            if len(lista) == 1 and tam.get(n, 0) < chico:
                componentes.remove(lista[0])
                cambio = True
                break
            huecos_ = [c for c in lista if c["tipo"] in ("fuente", "capacitor")]
            if len(lista) == 2 and len(huecos_) == 2:
                x, y = huecos_
                otro = lambda c: (c["b"], c["pb"]) if c["a"] == n else (c["a"], c["pa"])
                if x["b"] == n:
                    x["b"], x["pb"] = otro(y)
                else:
                    x["a"], x["pa"] = otro(y)
                x["tipo"] = "fuente"
                componentes.remove(y)
                cambio = True
                break
    return [c for c in componentes if c["a"] != c["b"]]


def reparar(nodos, total, separacion=18):
    pixeles = pixeles_por_nodo(nodos, total)
    for a in range(1, total + 1):
        for b in range(a + 1, total + 1):
            par = par_mas_cercano(pixeles, a, b)
            if par is None or par[2] > separacion:
                continue
            centro = (par[0] + par[1]) / 2
            eje, sentido = eje_entre(*par)
            de_frente = guia(nodos, a, centro, eje, -sentido) >= 20 and guia(nodos, b, centro, eje, sentido) >= 20
            sin_placas = min(placa(nodos, a, centro, eje, 30), placa(nodos, b, centro, eje, 30)) < 10
            if not de_frente or sin_placas:
                nodos[nodos == b] = a
                pixeles[a] = np.concatenate([pixeles[a], pixeles[b]])
                pixeles[b] = np.zeros((0, 2))
    return nodos


def tierras(componentes, nodos, crudo):
    grado = {}
    for c in componentes:
        for n, p in ((c["a"], c["pa"]), (c["b"], c["pb"]), (c.get("c"), c.get("pc"))):
            if n is not None:
                grado.setdefault(n, []).append(np.array(p))
    halladas = []
    alto, ancho = crudo.shape
    for n, toques in grado.items():
        if len(toques) != 1:
            continue
        ys, xs = np.nonzero(nodos == n)
        if len(xs) == 0:
            continue
        pix = np.stack([xs, ys], 1).astype(float)
        punta = pix[np.argmax(np.linalg.norm(pix - toques[0], axis=1))]
        x, y = int(punta[0]), int(punta[1])
        recorte = crudo[max(y - 10, 0):min(y + 40, alto), max(x - 30, 0):min(x + 30, ancho)]
        rayas = cv2.morphologyEx(recorte, cv2.MORPH_OPEN, cv2.getStructuringElement(cv2.MORPH_RECT, (9, 1)))
        cuantas, _, st, _ = cv2.connectedComponentsWithStats(rayas, 8)
        if sum(1 for k in range(1, cuantas) if st[k, cv2.CC_STAT_WIDTH] >= 9) >= 2:
            halladas.append({"tipo": "tierra", "a": n, "b": n, "pa": punta.tolist(), "pb": (punta + [0, 30]).tolist()})
    return halladas


def leer(ruta):
    original = cv2.imread(ruta)
    if original is None:
        raise ValueError("no pude abrir la imagen")
    original = iluminar(original)
    escala = 1400 / max(original.shape[:2])
    img = cv2.resize(original, None, fx=escala, fy=escala, interpolation=cv2.INTER_AREA)
    trazo = grosor(solo_circuito(tinta_de(img, 30), 80))
    escala *= float(np.clip(3.8 / trazo, 0.35, 1.5))
    img = cv2.resize(original, None, fx=escala, fy=escala, interpolation=cv2.INTER_AREA)
    crudo = cv2.bitwise_and(tinta_de(img, 30), hoja_de(img))
    tinta = solo_circuito(crudo, 80)
    logicas = compuertas(tinta, crudo)
    especiales = senoidales(tinta, crudo) + bobinas(tinta)
    tinta = sin_circulos(tinta, tinta)
    rectas = rectos(tinta, 22)
    nodos, total = nodos_de(rectas, 25)
    nodos = reparar(nodos, total)
    cables = ((nodos > 0) & (rectas > 0)).astype(np.uint8) * 255
    resto = cv2.subtract(tinta, cv2.dilate(cables, np.ones((5, 5), np.uint8)))
    componentes, sueltos = simbolos(resto, nodos, tinta, crudo)
    componentes += conectar_especiales(especiales, nodos)
    componentes = potenciometros(unir_partidos(componentes, nodos), nodos)
    unidos = {(x, y) for c in componentes for x in (c["a"], c["b"], c.get("c")) for y in (c["a"], c["b"], c.get("c")) if None not in (x, y)}
    componentes += huecos(nodos, total, componentes, 30, crudo)
    componentes += interruptores(sueltos, nodos, unidos)
    componentes += palancas(crudo, tinta, nodos, unidos)
    componentes = limpiar(componentes, nodos)
    componentes += conectar_compuertas(logicas, nodos)
    sondas = {c["a"] for c in componentes if c["tipo"] == "sonda"}
    componentes += [t for t in tierras(componentes, nodos, crudo) if t["a"] not in sondas]
    return {"nodos": total, "componentes": componentes, "ancho": img.shape[1], "alto": img.shape[0]}


if __name__ == "__main__":
    try:
        print(json.dumps(leer(sys.argv[1])))
    except Exception as e:
        print(json.dumps({"error": str(e)}))
        sys.exit(1)
