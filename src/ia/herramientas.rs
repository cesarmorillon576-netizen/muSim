use super::*;

pub(super) fn tiene_capacitor(netlist: &str) -> bool {
    netlist.lines().any(|l| l.trim_start().to_ascii_uppercase().starts_with('C'))
}

pub fn herramientas(netlist: &str, con_snapshots: bool) -> Value {
    let mut lista = herramientas_base();
    if let Some(v) = lista.as_array_mut()
        && con_snapshots
    {
        v.push(json!({
            "type": "function",
            "function": {
                "name": "comparar_con_snapshot",
                "description": "Compara el circuito actual con uno guardado antes: qué valores y piezas cambiaron, y cómo cambiaron los voltajes y corrientes. Sin argumentos regresa la lista de los que hay.",
                "parameters": {
                    "type": "object",
                    "properties": { "snapshot": { "type": "string", "description": "Número o nombre, por ejemplo 1" } }
                }
            }
        }));
    }
    if let Some(v) = lista.as_array_mut() {
        if !tiene_capacitor(netlist) {
            v.retain(|h| h["function"]["name"] != "calcular_rc_pasa_bajos");
            return lista;
        }
        v.insert(
            0,
            json!({
                "type": "function",
                "function": {
                    "name": "ajustar_pasa_bajos",
                    "description": "Cambia la resistencia del filtro RC pasa bajos para que corte en la frecuencia pedida. Calcula y aplica el cambio en un solo paso.",
                    "parameters": {
                        "type": "object",
                        "properties": {
                            "frecuencia_hz": { "type": "number", "description": "Frecuencia de corte en Hz" }
                        },
                        "required": ["frecuencia_hz"]
                    }
                }
            }),
        );
    }
    lista
}

pub(super) fn herramientas_base() -> Value {
    json!([
        {
            "type": "function",
            "function": {
                "name": "calcular_rc_pasa_bajos",
                "description": "Calcula la resistencia de un filtro RC pasa bajos para una frecuencia de corte, conservando el capacitor del circuito.",
                "parameters": {
                    "type": "object",
                    "properties": {
                        "frecuencia_hz": { "type": "number", "description": "Frecuencia de corte en Hz" }
                    },
                    "required": ["frecuencia_hz"]
                }
            }
        },
        {
            "type": "function",
            "function": {
                "name": "cambiar_valor",
                "description": "Cambia el valor de un componente de la netlist.",
                "parameters": {
                    "type": "object",
                    "properties": {
                        "componente": { "type": "string", "description": "Nombre del componente, por ejemplo R1" },
                        "valor": { "type": "string", "description": "Valor en notación SPICE, por ejemplo 3.18k o 100n. Para un potenciómetro puede ser 10k 30, que es el total y el porcentaje del cursor" },
                        "porcentaje": { "type": "number", "description": "Solo para potenciómetros, posición del cursor de 0 a 100" }
                    },
                    "required": ["componente"]
                }
            }
        },
        {
            "type": "function",
            "function": {
                "name": "quitar_componente",
                "description": "Quita un componente del circuito y sus cables. Úsala en vez de ponerle un valor enorme para desconectarlo.",
                "parameters": {
                    "type": "object",
                    "properties": {
                        "componente": { "type": "string", "description": "Nombre del componente, por ejemplo R1" }
                    },
                    "required": ["componente"]
                }
            }
        },
        {
            "type": "function",
            "function": {
                "name": "evitar_que_se_queme",
                "description": "Busca con el simulador el valor que debe tener un componente para que otro no se queme, y lo aplica. Sirve para LED, diodos y resistencias.",
                "parameters": {
                    "type": "object",
                    "properties": {
                        "cambiar": { "type": "string", "description": "Componente al que se le cambia el valor, por ejemplo R1, D2 o V1" },
                        "proteger": { "type": "string", "description": "Componente que no se debe quemar, por ejemplo D1" }
                    },
                    "required": ["cambiar", "proteger"]
                }
            }
        },
        {
            "type": "function",
            "function": {
                "name": "ajustar_valor",
                "description": "Busca con el simulador el valor exacto que debe tener un componente para que una medida llegue a un objetivo, y lo aplica. Ejemplos: que por el LED D1 pasen 15 mA (componente D2 o R1, medida I(D1), objetivo 15m). Que el nodo n2 tenga 5 V (medida V(n2), objetivo 5).",
                "parameters": {
                    "type": "object",
                    "properties": {
                        "componente": { "type": "string", "description": "Componente que se va a cambiar, por ejemplo R1 o D2" },
                        "medida": { "type": "string", "description": "Qué se mide: I(nombre) para corriente o V(nodo) para voltaje" },
                        "objetivo": { "type": "string", "description": "Valor que debe tener la medida, por ejemplo 15m o 5" }
                    },
                    "required": ["componente", "medida", "objetivo"]
                }
            }
        },
        {
            "type": "function",
            "function": {
                "name": "agregar_componente",
                "description": "Agrega cualquier componente al circuito y lo conecta a nodos que ya existen en el mapa. Las piezas de dos patas pueden ir en paralelo a otra.",
                "parameters": {
                    "type": "object",
                    "properties": {
                        "tipo": { "type": "string", "enum": ["resistencia", "capacitor", "electrolitico", "inductor", "fuente", "senoidal", "led", "diodo", "zener", "interruptor", "fusible", "foco", "amperimetro", "voltimetro", "potenciometro", "transistor_npn", "transistor_pnp", "amplificador", "and", "nand", "or", "not", "entrada_logica", "rele", "transformador"] },
                        "valor": { "type": "string", "description": "Valor en notación SPICE, por ejemplo 1k, 100n o 5. LED: su color (rojo, verde, azul, amarillo, naranja, blanco). Zener: su voltaje. Senoidal: amplitud y frecuencia, por ejemplo 5 1k. Foco: volts y watts, por ejemplo 12 5. Fusible: amperes. Interruptor: abierto o cerrado. Transformador: vueltas, por ejemplo 200:100" },
                        "en_paralelo_a": { "type": "string", "description": "Para piezas de dos patas: componente al que va en paralelo, por ejemplo R3" },
                        "nodo_a": { "type": "string", "description": "Para piezas de dos patas: primer nodo. En LED y diodos es el ánodo, en fuentes el +" },
                        "nodo_b": { "type": "string", "description": "Para piezas de dos patas: segundo nodo. En LED y diodos es el cátodo" },
                        "nodos": { "type": "array", "items": { "type": "string" }, "description": "Todos los nodos en orden. Potenciómetro: extremo, extremo, cursor. Transistor: colector, base, emisor. Amplificador: entrada −, entrada +, salida. AND, NAND, OR: A, B, salida. NOT: entrada, salida. Entrada lógica: solo su salida, y su valor es 0 o 1. Relé: bobina +, bobina −, contacto, contacto. Transformador: primario, primario, secundario, secundario" }
                    },
                    "required": ["tipo"]
                }
            }
        },
        {
            "type": "function",
            "function": {
                "name": "cambiar_dominio",
                "description": "Cambia cómo se ve el circuito en el lienzo: en el tiempo, en s (Laplace, con H(s), polos y ceros) o en fasores a una frecuencia. En fasores regresa el voltaje de cada nodo como magnitud y ángulo.",
                "parameters": {
                    "type": "object",
                    "properties": {
                        "dominio": { "type": "string", "enum": ["tiempo", "s", "fasores"] },
                        "frecuencia_hz": { "type": "number", "description": "Solo para fasores, por ejemplo 1000" }
                    },
                    "required": ["dominio"]
                }
            }
        },
        {
            "type": "function",
            "function": {
                "name": "punto_de_operacion",
                "description": "Simula el circuito en DC y devuelve el voltaje de cada nodo y la corriente de cada componente.",
                "parameters": { "type": "object", "properties": {} }
            }
        },
        {
            "type": "function",
            "function": {
                "name": "revisar_limites",
                "description": "Revisa si algún componente se quema: corriente de los LED y potencia de las resistencias contra su límite.",
                "parameters": { "type": "object", "properties": {} }
            }
        }
    ])
}

pub fn formato(v: f64) -> String {
    if v.abs() < 1e-12 {
        return "0".into();
    }
    let (escala, sufijo) = [
        (1e6, "meg"),
        (1e3, "k"),
        (1.0, ""),
        (1e-3, "m"),
        (1e-6, "u"),
        (1e-9, "n"),
        (1e-12, "p"),
    ]
    .into_iter()
    .find(|(e, _)| v.abs() >= *e * 0.9995)
    .unwrap_or((1e-12, "p"));
    let n = v / escala;
    let decimales = if n.abs() < 10.0 {
        2
    } else if n.abs() < 100.0 {
        1
    } else {
        0
    };
    let texto = format!("{n:.decimales$}");
    let texto = if texto.contains('.') {
        texto.trim_end_matches('0').trim_end_matches('.')
    } else {
        &texto
    };
    format!("{texto}{sufijo}")
}

pub(super) fn numero(v: &Value) -> Option<f64> {
    v.as_f64().or_else(|| v.as_str().and_then(spice::valor))
}

pub fn calcular_rc(netlist: &str, frecuencia: f64) -> Result<String, String> {
    if frecuencia.is_nan() || frecuencia <= 0.0 {
        return Err("la frecuencia debe ser mayor que cero".into());
    }
    let c = netlist
        .lines()
        .find_map(|l| {
            let p: Vec<&str> = l.split_whitespace().collect();
            (p.len() >= 4 && p[0].to_ascii_lowercase().starts_with('c'))
                .then(|| spice::valor(p[3]))
                .flatten()
        })
        .ok_or("el circuito no tiene capacitor, así que no es un filtro RC")?;
    let r = 1.0 / (2.0 * PI * frecuencia * c);
    Ok(json!({ "r": formato(r), "c": formato(c) }).to_string())
}

pub fn ajustar_pasa_bajos(netlist: &str, frecuencia: f64) -> Result<(String, String), String> {
    let calculo: Value =
        serde_json::from_str(&calcular_rc(netlist, frecuencia)?).map_err(|e| e.to_string())?;
    let r = calculo["r"].as_str().unwrap_or_default();
    let nombre = netlist
        .lines()
        .filter_map(|l| l.split_whitespace().next())
        .find(|n| n.to_ascii_lowercase().starts_with('r') && cambiable(n))
        .ok_or("el circuito no tiene resistencia")?;
    let nueva = cambiar_valor(netlist, nombre, r)?;
    Ok((
        nueva,
        format!(
            "{nombre} ahora vale {r} (capacitor {})",
            calculo["c"].as_str().unwrap_or("?")
        ),
    ))
}

fn lineas_del_pot<'a>(netlist: &'a str, nombre: &str) -> Option<(Vec<&'a str>, Vec<&'a str>)> {
    let buscar = |sufijo: &str| {
        netlist.lines().map(|l| l.split_whitespace().collect::<Vec<_>>()).find(|p| p.len() >= 4 && p[0].eq_ignore_ascii_case(&format!("{nombre}{sufijo}")))
    };
    Some((buscar("A")?, buscar("B")?))
}

fn es_pot(netlist: &str, nombre: &str) -> bool {
    nombre.to_uppercase().starts_with("RV") && lineas_del_pot(netlist, nombre).is_some()
}

pub(super) fn cambiar_pot(netlist: &str, nombre: &str, args: &Value) -> Result<(String, String), String> {
    let (a, b) = lineas_del_pot(netlist, nombre).ok_or(format!("no existe el potenciómetro {nombre}"))?;
    let (va, vb) = (spice::valor(a[3]).unwrap_or(0.0), spice::valor(b[3]).unwrap_or(0.0));
    let mut total = va + vb;
    let mut giro = if total > 0.0 { vb / total * 100.0 } else { 50.0 };
    let texto = args["valor"].as_str().map(str::to_string).or_else(|| args["valor"].as_f64().map(formato)).unwrap_or_default();
    let partes: Vec<&str> = texto.split_whitespace().collect();
    let mut cambio = false;
    for (k, parte) in partes.iter().enumerate() {
        if let Some(p) = parte.strip_suffix('%').and_then(|p| p.parse::<f64>().ok()) {
            giro = p;
        } else if k == 1 && let Ok(p) = parte.parse::<f64>() {
            giro = p;
        } else if let Some(v) = spice::valor(parte.trim_end_matches('Ω')) {
            total = v;
        } else {
            continue;
        }
        cambio = true;
    }
    if let Some(p) = args["porcentaje"].as_f64().or_else(|| args["porcentaje"].as_str().and_then(|p| p.trim_end_matches('%').parse().ok())) {
        giro = p;
        cambio = true;
    }
    if !cambio || total <= 0.0 {
        return Err("para el potenciómetro manda el valor total, el porcentaje del cursor, o los dos, por ejemplo 10k 30".into());
    }
    let giro = giro.clamp(0.0, 100.0);
    let mitad_a = formato((total * (1.0 - giro / 100.0)).max(1e-3));
    let mitad_b = formato((total * giro / 100.0).max(1e-3));
    let mut lineas: Vec<String> = netlist
        .lines()
        .map(|l| {
            let p: Vec<&str> = l.split_whitespace().collect();
            match p.first() {
                Some(n) if n.eq_ignore_ascii_case(a[0]) => format!("{} {} {} {mitad_a}", p[0], p[1], p[2]),
                Some(n) if n.eq_ignore_ascii_case(b[0]) => format!("{} {} {} {mitad_b}", p[0], p[1], p[2]),
                _ => l.to_string(),
            }
        })
        .collect();
    lineas.push(format!("* valor {nombre} {} {}", formato(total), giro.round()));
    Ok((lineas.join("\n"), format!("{nombre} quedó en {} al {}%", formato(total), giro.round())))
}

pub fn cambiar_valor(netlist: &str, nombre: &str, valor: &str) -> Result<String, String> {
    let valor = valor.trim().trim_end_matches(['V', 'v']).trim();
    spice::valor(valor).ok_or(format!("«{valor}» no es un valor válido"))?;
    let mut resultado = Err(format!("no existe el componente {nombre}"));
    let lineas: Vec<String> = netlist
        .lines()
        .map(|l| {
            let p: Vec<&str> = l.split_whitespace().collect();
            if p.len() < 4 || !p[0].eq_ignore_ascii_case(nombre) {
                return l.to_string();
            }
            let nuevo = if p[3].starts_with("DZ") {
                format!("DZ{}", valor.replace('.', "_"))
            } else if spice::valor(p[3]).is_some() && cambiable(p[0]) {
                valor.to_string()
            } else {
                resultado = Err(sin_valor(netlist, nombre));
                return l.to_string();
            };
            resultado = Ok(());
            let mut p: Vec<String> = p.iter().map(|s| s.to_string()).collect();
            p[3] = nuevo;
            p.join(" ")
        })
        .collect();
    resultado
        .map(|_| lineas.join("\n"))
        .map_err(|e| format!("{e}. Usa un componente que en el mapa tenga se_puede_cambiar en true"))
}

pub fn cambiable(nombre: &str) -> bool {
    let n = nombre.to_ascii_uppercase();
    !["RSW", "RV", "Q", "B", "VAM", "RLP", "RF", "RK", "RT", "LT", "S", "K"].iter().any(|x| n.starts_with(x))
}

pub fn amable(nombre: &str) -> String {
    let n = nombre.trim();
    let u = n.to_uppercase();
    let digito_tras = |x: &str| u.starts_with(x) && u[x.len()..].starts_with(|c: char| c.is_ascii_digit());
    let sin_final = |t: &str, finales: &[char]| t.strip_suffix(finales).unwrap_or(t).to_string();
    if ["RSW", "RLP", "RVM", "VAM", "VIN"].iter().any(|x| digito_tras(x)) || (digito_tras("RF") && !u.ends_with(['A', 'B'])) {
        n[1..].to_string()
    } else if digito_tras("RV") && u.ends_with(['A', 'B']) {
        sin_final(n, &['A', 'B', 'a', 'b'])
    } else if digito_tras("RK") && u.ends_with('B') {
        sin_final(&n[1..], &['B', 'b'])
    } else if digito_tras("SK") || digito_tras("KT") {
        n[1..].to_string()
    } else if (digito_tras("RT") || digito_tras("LT")) && u.ends_with(['P', 'S']) {
        sin_final(&n[1..], &['P', 'S', 'p', 's'])
    } else if u.starts_with('B') && ["U", "AND", "NAND", "OR", "NOT"].iter().any(|x| u[1..].starts_with(x)) {
        n[1..].to_string()
    } else {
        n.to_string()
    }
}

fn sin_lineas_de(netlist: &str, n: &str) -> (Vec<String>, usize) {
    let suya = |primera: &str| {
        let p = primera.to_uppercase();
        [n.to_string(), format!("R{n}"), format!("V{n}"), format!("B{n}"), format!("L{n}"), format!("K{n}"), format!("S{n}")]
            .iter()
            .any(|base| p.strip_prefix(base.as_str()).is_some_and(|resto| ["", "A", "B", "P", "S"].contains(&resto)))
    };
    let mut quitadas = 0;
    let mut lineas: Vec<String> = Vec::new();
    for l in netlist.lines() {
        let p: Vec<&str> = l.split_whitespace().collect();
        let es_suya = match p.as_slice() {
            ["*", "aguanta", x, ..] | ["*", "pieza", x, ..] | ["*", "valor", x, ..] => x.eq_ignore_ascii_case(n) || suya(x),
            [primera, ..] if !primera.starts_with(['*', '.']) => suya(primera),
            _ => false,
        };
        if es_suya {
            quitadas += usize::from(!p[0].starts_with('*'));
        } else {
            lineas.push(l.to_string());
        }
    }
    (lineas, quitadas)
}

pub(super) fn quitar_componente(netlist: &str, nombre: &str) -> Result<String, String> {
    let n = amable(nombre).to_uppercase();
    if n.is_empty() {
        return Err("falta el nombre del componente".into());
    }
    let (mut lineas, quitadas) = sin_lineas_de(netlist, &n);
    if quitadas == 0 {
        return Err(format!("no encontré {nombre} en el circuito"));
    }
    lineas.push(format!("* quitar {n}"));
    Ok(lineas.join("\n"))
}

pub(super) fn cambiar_especial(netlist: &str, nombre: &str, valor: &str) -> Option<Result<(String, String), String>> {
    let n = amable(nombre).to_uppercase();
    let lineas: Vec<Vec<&str>> = netlist.lines().map(|l| l.split_whitespace().collect()).filter(|p: &Vec<&str>| !p.is_empty()).collect();
    let linea = |nombre: String| lineas.iter().find(|p| p[0].eq_ignore_ascii_case(&nombre) && p.len() >= 3);
    let con = |x: &str| n.starts_with(x) && n[x.len()..].starts_with(|c: char| c.is_ascii_digit());
    let nodos: Vec<String> = if con("SW") {
        linea(format!("R{n}")).map(|p| vec![p[1].into(), p[2].into()])?
    } else if con("LP") {
        linea(format!("R{n}")).map(|p| vec![p[1].into(), p[2].into()])?
    } else if con("F") {
        linea(format!("R{n}")).map(|p| vec![p[1].into(), p[2].into()])?
    } else if con("IN") {
        linea(format!("V{n}")).map(|p| vec![p[1].into()])?
    } else if con("K") {
        linea(format!("S{n}")).filter(|p| p.len() >= 5).map(|p| vec![p[3].into(), p[4].into(), p[1].into(), p[2].into()])?
    } else if con("T") {
        let a = linea(format!("R{n}P"))?;
        let b = linea(format!("L{n}P"))?;
        let c = linea(format!("R{n}S"))?;
        let d = linea(format!("L{n}S"))?;
        vec![a[1].into(), b[2].into(), c[1].into(), d[2].into()]
    } else if con("U") {
        let p = linea(format!("B{n}"))?;
        let texto = p[3..].join(" ");
        let entradas: Vec<&str> = texto.split("V(").skip(1).filter_map(|x| x.split(')').next()).collect();
        vec![entradas.get(1)?.to_string(), entradas.first()?.to_string(), p[1].into()]
    } else {
        return None;
    };
    let amigable = format!("{n} {} {}", nodos.join(" "), valor.trim());
    Some((|| {
        let pieza = crate::circuito::Circuito::pieza(&amigable)?;
        let spice = crate::circuito::Circuito::spice_de_pieza(&amigable)?;
        let (mut lineas, _) = sin_lineas_de(netlist, &n);
        lineas.extend(spice.lines().map(String::from));
        lineas.push(format!("* valor {n} {}", pieza.valor));
        Ok((lineas.join("\n"), format!("{n} quedó en {}", pieza.valor)))
    })())
}

pub(super) fn resolver(netlist: &str, nombre: &str) -> String {
    let lineas: Vec<Vec<&str>> = netlist.lines().map(|l| l.split_whitespace().collect()).collect();
    if lineas.iter().any(|p| p.first().is_some_and(|n| n.eq_ignore_ascii_case(nombre))) {
        return nombre.to_string();
    }
    let propio = amable(nombre);
    for interno in [format!("R{propio}"), format!("V{propio}"), format!("B{propio}")] {
        if amable(&interno).eq_ignore_ascii_case(&propio) && lineas.iter().any(|p| p.first().is_some_and(|n| n.eq_ignore_ascii_case(&interno))) {
            return interno;
        }
    }
    let usan: Vec<&str> = lineas
        .iter()
        .filter(|p| p.len() >= 4 && p[3].eq_ignore_ascii_case(nombre))
        .map(|p| p[0])
        .collect();
    match usan[..] {
        [unico] => unico.to_string(),
        _ => nombre.to_string(),
    }
}

pub(super) fn valor_actual(netlist: &str, nombre: &str) -> Option<f64> {
    if !cambiable(nombre) {
        return None;
    }
    netlist.lines().find_map(|l| {
        let p: Vec<&str> = l.split_whitespace().collect();
        (p.len() >= 4 && p[0].eq_ignore_ascii_case(nombre))
            .then(|| spice::valor(&p[3].trim_start_matches("DZ").replace('_', ".")))
            .flatten()
    })
}

pub(super) fn medir(netlist: &str, medida: &str) -> Result<f64, String> {
    let op = spice::operacion(netlist)?;
    let m = medida.trim();
    let (lista, nombre) = match m.get(..2).map(|x| x.to_ascii_uppercase()) {
        Some(x) if x == "I(" => (&op.corrientes, &m[2..]),
        Some(x) if x == "V(" => (&op.voltajes, &m[2..]),
        _ => return Err(format!("«{medida}» no es una medida: usa I(nombre) o V(nodo)")),
    };
    let nombre = nombre.trim_end_matches(')');
    let interno = if m.starts_with(['I', 'i']) { resolver(netlist, nombre) } else { nombre.to_string() };
    lista
        .iter()
        .find(|(n, _)| n.eq_ignore_ascii_case(nombre) || n.eq_ignore_ascii_case(&interno))
        .map(|(_, v)| if m.starts_with(['I', 'i']) { v.abs() } else { *v })
        .ok_or(format!("no encuentro {medida} en el circuito"))
}

pub(super) fn texto_de(netlist: &str, nombre: &str, v: f64) -> String {
    let zener = netlist.lines().any(|l| {
        let p: Vec<&str> = l.split_whitespace().collect();
        p.len() >= 4 && p[0].eq_ignore_ascii_case(nombre) && p[3].starts_with("DZ")
    });
    let (escala, sufijo) = if zener {
        (1.0, "")
    } else {
        [(1e6, "meg"), (1e3, "k"), (1.0, ""), (1e-3, "m"), (1e-6, "u"), (1e-9, "n")]
            .into_iter()
            .find(|(e, _)| v.abs() >= *e)
            .unwrap_or((1e-12, "p"))
    };
    let n = format!("{:.5}", v / escala);
    format!("{}{sufijo}", n.trim_end_matches('0').trim_end_matches('.'))
}

pub(super) fn resistencia_vecina(netlist: &str, nombre: &str) -> Option<String> {
    let nombre = resolver(netlist, nombre);
    let lineas: Vec<Vec<&str>> = netlist.lines().map(|l| l.split_whitespace().collect()).filter(|p: &Vec<&str>| p.len() >= 4).collect();
    let suyos: Vec<&str> = lineas.iter().find(|p| p[0].eq_ignore_ascii_case(&nombre))?[1..3].iter().copied().filter(|n| *n != "0").collect();
    lineas
        .iter()
        .filter(|p| !p[0].eq_ignore_ascii_case(&nombre) && p[0].to_uppercase().starts_with('R') && valor_actual(netlist, p[0]).is_some())
        .find(|p| p[1..3].iter().any(|n| suyos.contains(n)))
        .map(|p| p[0].to_string())
}

fn sin_valor(netlist: &str, nombre: &str) -> String {
    match resistencia_vecina(netlist, nombre) {
        Some(r) => format!("{} no tiene un valor que se pueda cambiar. Para protegerlo usa evitar_que_se_queme con cambiar {r} y proteger {}", amable(nombre), amable(nombre)),
        None => format!("{} no tiene un valor que se pueda cambiar. Usa un componente que en el mapa tenga se_puede_cambiar en true", amable(nombre)),
    }
}

pub fn ajustar_valor(netlist: &str, nombre: &str, medida: &str, objetivo: f64) -> Result<(String, String), String> {
    if valor_actual(netlist, nombre).is_none()
        && let Some(vecina) = resistencia_vecina(netlist, nombre)
    {
        return ajustar_valor(netlist, &vecina, medida, objetivo);
    }
    let inicial = valor_actual(netlist, nombre).ok_or(sin_valor(netlist, nombre))?;
    let prueba = |v: f64| -> Result<f64, String> { medir(&cambiar_valor(netlist, nombre, &texto_de(netlist, nombre, v))?, medida) };
    prueba(inicial)?;
    let resistencia = nombre.to_uppercase().starts_with('R');
    let (bajo, alto) = if resistencia { ((inicial * 1e-3).min(0.1), (inicial * 1e3).max(1e7)) } else { (inicial * 1e-3, inicial * 1e3) };
    let decadas = (alto / bajo).log10();
    let n = (decadas * 8.0).ceil() as usize;
    let puntos: Vec<f64> = (0..=n).map(|k| bajo * 10f64.powf(decadas * k as f64 / n as f64)).collect();
    let mut anterior: Option<(f64, f64)> = None;
    let mut mejor = (inicial, f64::INFINITY);
    let mut tramo = None;
    for &v in &puntos {
        let Ok(m) = prueba(v) else { continue };
        let error = m - objetivo;
        if error.abs() < mejor.1 {
            mejor = (v, error.abs());
        }
        if let Some((va, ea)) = anterior
            && ea.signum() != error.signum()
        {
            tramo = Some((va, v, ea));
            break;
        }
        anterior = Some((v, error));
    }
    let valor = match tramo {
        Some((mut a, mut b, ea)) => {
            for _ in 0..30 {
                let medio = (a * b).sqrt();
                let em = prueba(medio)? - objetivo;
                if em.signum() == ea.signum() { a = medio } else { b = medio }
            }
            (a * b).sqrt()
        }
        None => {
            let logrado = prueba(mejor.0)?;
            return Err(format!(
                "ningún valor de {nombre} entre {} y {} logra {medida} = {}. Lo más cerca es {} con {medida} = {}",
                texto_de(netlist, nombre, puntos[0]), texto_de(netlist, nombre, puntos[n]), formato(objetivo),
                texto_de(netlist, nombre, mejor.0), formato(logrado)
            ));
        }
    };
    let texto = texto_de(netlist, nombre, valor);
    let nueva = cambiar_valor(netlist, nombre, &texto)?;
    let logrado = medir(&nueva, medida)?;
    Ok((nueva, format!("{nombre} ahora vale {texto} y con eso {medida} = {}", formato(logrado))))
}

pub fn evitar_que_se_queme(netlist: &str, cambiar: &str, proteger: &str) -> Result<(String, String), String> {
    let (cambiar, proteger) = (&resolver(netlist, cambiar), &resolver(netlist, proteger));
    let modelo = |n: &str| {
        netlist
            .lines()
            .map(|l| l.split_whitespace().collect::<Vec<_>>())
            .find(|p| p.len() >= 4 && p[0].eq_ignore_ascii_case(n))
            .map(|p| p[3].to_ascii_uppercase())
    };
    let tiene_limite = |n: &str| {
        let m = modelo(n).unwrap_or_default();
        m.starts_with("LED") || m.starts_with("DIODO") || n.to_ascii_uppercase().starts_with('R')
    };
    if !tiene_limite(proteger) && tiene_limite(cambiar) && valor_actual(netlist, proteger).is_some() && valor_actual(netlist, cambiar).is_none() {
        return evitar_que_se_queme(netlist, proteger, cambiar);
    }
    if valor_actual(netlist, cambiar).is_none()
        && let Some(vecina) = resistencia_vecina(netlist, proteger).or_else(|| resistencia_vecina(netlist, cambiar))
    {
        return evitar_que_se_queme(netlist, &vecina, proteger);
    }
    let linea: Vec<&str> = netlist
        .lines()
        .map(|l| l.split_whitespace().collect::<Vec<_>>())
        .find(|p| p.len() >= 4 && p[0].eq_ignore_ascii_case(proteger))
        .ok_or(format!("no existe el componente {proteger}"))?;
    let objetivo = match (linea[0].chars().next().map(|c| c.to_ascii_uppercase()), linea[3].to_ascii_uppercase()) {
        (Some('D'), m) if m.starts_with("LED") => spice::LIMITE_LED * 0.75,
        (Some('D'), m) if m == "DIODO" => spice::LIMITE_DIODO * 0.75,
        (Some('D'), m) if m == "DIODO_1N4007" => spice::LIMITE_1N4007 * 0.75,
        (Some('R'), _) if amable(linea[0]).to_uppercase().starts_with('F') && amable(linea[0]) != linea[0] => {
            spice::aguante_de(netlist, linea[0]).unwrap_or(1.0) * 0.75
        }
        (Some('R'), _) => {
            let r = spice::valor(linea[3]).ok_or("la resistencia no tiene valor")?;
            (spice::aguante_de(netlist, linea[0]).unwrap_or(spice::LIMITE_RESISTENCIA) * 0.75 / r).sqrt()
        }
        _ => return Err(format!("{} no tiene un límite que revisar. Sirve para LED, diodos, resistencias, focos y fusibles", amable(proteger))),
    };
    let actual = medir(netlist, &format!("I({})", linea[0]))?;
    if actual <= objetivo {
        return Err(format!("{} no se quema: lleva {}A y aguanta hasta {}A", amable(proteger), formato(actual), formato(objetivo / 0.75)));
    }
    let quemados = |red: &str| -> Vec<String> {
        spice::revisar(red)
            .map(|v| v.into_iter().filter(|r| r.se_quema).map(|r| r.componente).collect())
            .unwrap_or_default()
    };
    let mut meta = objetivo;
    for _ in 0..12 {
        let (nueva, texto) = ajustar_valor(netlist, cambiar, &format!("I({})", linea[0]), meta)?;
        let siguen = quemados(&nueva);
        if !siguen.iter().any(|q| amable(q).eq_ignore_ascii_case(&amable(cambiar)) || amable(q).eq_ignore_ascii_case(&amable(proteger))) {
            return Ok((nueva, texto));
        }
        meta *= 0.85;
    }
    Err(format!("no encontré un valor de {cambiar} con el que ni {cambiar} ni {proteger} se quemen"))
}

pub fn punto_de_operacion(netlist: &str) -> Result<String, String> {
    let op = spice::operacion(netlist)?;
    let voltajes: serde_json::Map<String, Value> = op
        .voltajes
        .iter()
        .map(|(n, v)| (n.clone(), json!(format!("{}V", formato(*v)))))
        .collect();
    let corrientes: serde_json::Map<String, Value> = op
        .corrientes
        .iter()
        .map(|(n, i)| (n.clone(), json!(format!("{}A", formato(i.abs())))))
        .collect();
    Ok(json!({ "voltajes": voltajes, "corrientes": corrientes }).to_string())
}

pub fn revisar_limites(netlist: &str) -> Result<String, String> {
    let revisiones: Vec<Value> = spice::revisar(netlist)?
        .into_iter()
        .map(|r| {
            json!({
                "componente": r.componente,
                "medida": r.medida,
                "limite": r.limite,
                "se_quema": r.se_quema
            })
        })
        .collect();
    Ok(Value::Array(revisiones).to_string())
}

pub(super) fn agregar_componente(netlist: &str, args: &Value) -> Result<(String, String), String> {
    let texto = |k: &str| args[k].as_str().map(str::trim).filter(|x| !x.is_empty()).map(String::from).or_else(|| args[k].as_f64().map(formato));
    let tipo = texto("tipo").unwrap_or_default().to_lowercase().replace(['á', 'é', 'í', 'ó', 'ú'], "").replace(' ', "_");
    let valor = texto("valor");
    let (prefijo, defecto, patas): (&str, &str, usize) = match tipo.as_str() {
        "resistencia" => ("R", "1k", 2),
        "capacitor" => ("C", "100n", 2),
        "electrolitico" | "electroltico" => ("CE", "100u", 2),
        "inductor" | "bobina" => ("L", "10m", 2),
        "fuente" => ("V", "5", 2),
        "senoidal" => ("V", "5 1k", 2),
        "led" => ("D", "rojo", 2),
        "diodo" => ("D", "1N4148", 2),
        "zener" => ("D", "5.1", 2),
        "interruptor" => ("SW", "cerrado", 2),
        "fusible" => ("F", "1", 2),
        "foco" => ("LP", "12 5", 2),
        "amperimetro" | "ampermetro" => ("AM", "", 2),
        "voltimetro" | "voltmetro" => ("VM", "", 2),
        "potenciometro" | "potencimetro" => ("RV", "10k 50", 3),
        "transistor" | "transistor_npn" | "npn" => ("Q", "QNPN", 3),
        "transistor_pnp" | "pnp" => ("Q", "QPNP", 3),
        "amplificador" | "amplificador_operacional" | "opamp" => ("U", "12", 3),
        "and" => ("AND", "5", 3),
        "nand" => ("NAND", "5", 3),
        "or" => ("OR", "5", 3),
        "not" => ("NOT", "5", 2),
        "rele" | "rel" => ("K", "5", 4),
        "transformador" => ("T", "200:100", 4),
        "entrada_logica" | "entrada_lgica" | "entrada" => ("IN", "1", 1),
        otro => return Err(format!("no sé agregar «{otro}»")),
    };
    let tierra = |n: String| if n.eq_ignore_ascii_case("tierra") || n.eq_ignore_ascii_case("gnd") { "0".to_string() } else { n };
    let nodos: Vec<String> = if let Some(lista) = args["nodos"].as_array() {
        lista.iter().filter_map(|n| n.as_str().map(|x| tierra(x.trim().to_string()))).collect()
    } else if let Some(otro) = texto("en_paralelo_a") {
        let otro = resolver(netlist, &otro);
        netlist
            .lines()
            .map(|l| l.split_whitespace().collect::<Vec<_>>())
            .find(|p| p.len() >= 3 && p[0].eq_ignore_ascii_case(&otro))
            .map(|p| vec![p[1].to_string(), p[2].to_string()])
            .ok_or(format!("no encuentro {otro} en el circuito"))?
    } else {
        let nodo = |k: &str| texto(k).map(tierra).ok_or(format!("falta en_paralelo_a, nodos o {k}"));
        if patas == 1 { vec![nodo("nodo_a")?] } else { vec![nodo("nodo_a")?, nodo("nodo_b")?] }
    };
    if nodos.len() != patas {
        return Err(format!("{tipo} lleva {patas} nodos en la lista nodos"));
    }
    let existe = |n: &str| n == "0" || netlist.lines().any(|l| l.split_whitespace().skip(1).take(4).any(|x| x == n));
    if let Some(falta) = nodos.iter().find(|n| !existe(n)) {
        return Err(format!("el nodo {falta} tiene que existir en el mapa"));
    }
    let valor = valor.unwrap_or_else(|| defecto.to_string());
    let valor = match tipo.as_str() {
        "led" => format!("LED_{}", valor.to_uppercase()),
        "diodo" => if valor.contains("4007") { "DIODO_1N4007".into() } else { "DIODO".into() },
        "zener" => format!("DZ{}", valor.trim_end_matches(['V', 'v']).replace('.', "_")),
        "senoidal" => {
            let mut p = valor.split_whitespace();
            format!("SIN(0 {} {})", p.next().unwrap_or("5"), p.next().unwrap_or("1k"))
        }
        _ => valor,
    };
    let nombres: Vec<String> = netlist
        .lines()
        .filter_map(|l| l.strip_prefix("* pieza ").or(Some(l)))
        .filter_map(|l| l.split_whitespace().next())
        .map(str::to_uppercase)
        .collect();
    let usado = |n: &str| {
        nombres.iter().any(|t| {
            let sin_letra = t.get(1..).unwrap_or_default();
            [t.as_str(), sin_letra].iter().any(|x| x.strip_prefix(n).is_some_and(|resto| matches!(resto, "" | "A" | "B" | "P" | "S")))
        })
    };
    let nombre = (1..).map(|k| format!("{prefijo}{k}")).find(|n| !usado(n)).unwrap_or_default();
    let amable = format!("{nombre} {} {valor}", nodos.join(" ")).trim().to_string();
    let spice = crate::circuito::Circuito::spice_de_pieza(&amable)?;
    let nueva = format!("{}\n{spice}\n* pieza {amable}\n", netlist.trim_end());
    let que = if tipo == "led" { "LED".to_string() } else { tipo.replace('_', " ") };
    Ok((nueva, format!("agregué {nombre} ({que}) entre {}", nodos.join(", "))))
}

pub fn usar_herramienta(actual: &mut String, dominio: &mut Option<(String, f64)>, snapshots: &[(String, String)], nombre: &str, args: &Value) -> String {
    let antes = actual.clone();
    let resultado = match nombre {
        "ajustar_pasa_bajos" => numero(&args["frecuencia_hz"])
            .ok_or("falta frecuencia_hz".to_string())
            .and_then(|f| ajustar_pasa_bajos(&*actual, f))
            .map(|(nueva, texto)| {
                *actual = nueva;
                texto
            }),
        "calcular_rc_pasa_bajos" => numero(&args["frecuencia_hz"])
            .ok_or("falta frecuencia_hz".to_string())
            .and_then(|f| calcular_rc(&*actual, f)),
        "cambiar_valor" if es_pot(&*actual, &amable(args["componente"].as_str().unwrap_or(""))) => {
            let nombre = amable(args["componente"].as_str().unwrap_or(""));
            cambiar_pot(&*actual, &nombre, args).map(|(nueva, texto)| {
                *actual = nueva;
                texto
            })
        }
        "cambiar_valor"
            if cambiar_especial(&*actual, &amable(args["componente"].as_str().unwrap_or("")), "1").is_some() =>
        {
            let crudo = args["valor"].as_str().map(str::to_string).or_else(|| args["valor"].as_f64().map(formato)).unwrap_or_default();
            cambiar_especial(&*actual, &amable(args["componente"].as_str().unwrap_or("")), &crudo).unwrap_or(Err("no pude cambiarlo".into())).map(|(nueva, texto)| {
                *actual = nueva;
                texto
            })
        }
        "cambiar_valor" => {
            let valor = args["valor"]
                .as_str()
                .and_then(|v| v.split_whitespace().next())
                .map(|v| v.trim_end_matches(['Ω', 'F', 'H', 'V']).to_string())
                .or_else(|| args["valor"].as_f64().map(formato))
                .unwrap_or_default();
            cambiar_valor(&*actual, &resolver(&*actual, args["componente"].as_str().unwrap_or("")), &valor).map(
                |nueva| {
                    *actual = nueva;
                    "listo".to_string()
                },
            )
        }
        "quitar_componente" => quitar_componente(&*actual, args["componente"].as_str().unwrap_or("")).map(|nueva| {
            *actual = nueva;
            "listo".to_string()
        }),
        "evitar_que_se_queme" => evitar_que_se_queme(
            &*actual,
            &resolver(&*actual, args["cambiar"].as_str().unwrap_or("")),
            &resolver(&*actual, args["proteger"].as_str().unwrap_or("")),
        )
        .map(|(nueva, texto)| {
            *actual = nueva;
            texto
        }),
        "ajustar_valor" => numero(&args["objetivo"])
            .ok_or("falta objetivo".to_string())
            .and_then(|o| {
                ajustar_valor(
                    &*actual,
                    &resolver(&*actual, args["componente"].as_str().unwrap_or("")),
                    args["medida"].as_str().unwrap_or(""),
                    o,
                )
            })
            .map(|(nueva, texto)| {
                *actual = nueva;
                texto
            }),
        "agregar_componente" => agregar_componente(&*actual, args).map(|(nueva, texto)| {
            *actual = nueva;
            texto
        }),
        "punto_de_operacion" => punto_de_operacion(&*actual),
        "revisar_limites" => revisar_limites(&*actual),
        "cambiar_dominio" => cambiar_dominio(&*actual, args).map(|(d, f, texto)| {
            *dominio = Some((d, f));
            texto
        }),
        "comparar_con_snapshot" => comparar_con_snapshot(&*actual, snapshots, args["snapshot"].as_str().map(String::from).or_else(|| args["snapshot"].as_f64().map(|n| format!("{n}"))).unwrap_or_default().trim()),
        otro => Err(format!("no existe la herramienta {otro}")),
    };
    let mut texto = resultado.unwrap_or_else(|e| format!("error: {e}"));
    if *actual != antes
        && let Ok(revision) = spice::revisar(&*actual)
    {
        let quemados: Vec<String> = revision.iter().filter(|r| r.se_quema).map(|r| format!("{} ({} y aguanta {})", r.componente, r.medida, r.limite)).collect();
        if !quemados.is_empty() {
            texto.push_str(&format!(". Ojo, con este cambio se quema: {}", quemados.join(", ")));
            let primero = revision.iter().find(|r| r.se_quema).map(|r| r.componente.clone()).unwrap_or_default();
            if let Some(vecina) = resistencia_vecina(&*actual, &primero) {
                texto.push_str(&format!(". Para arreglarlo usa evitar_que_se_queme con cambiar {} y proteger {}", amable(&vecina), amable(&primero)));
            }
        }
    }
    texto
}

pub fn comparar_con_snapshot(netlist: &str, snapshots: &[(String, String)], cual: &str) -> Result<String, String> {
    let lista = || snapshots.iter().enumerate().map(|(k, (n, _))| format!("{}: {n}", k + 1)).collect::<Vec<_>>().join("\n");
    let elegido = cual
        .parse::<usize>()
        .ok()
        .and_then(|k| snapshots.get(k.wrapping_sub(1)))
        .or_else(|| snapshots.iter().find(|(n, _)| !cual.is_empty() && n.to_lowercase().contains(&cual.to_lowercase())));
    let Some((nombre, viejo)) = elegido else {
        return if snapshots.is_empty() { Err("no hay snapshots".into()) } else { Ok(format!("Estos son los que hay:\n{}", lista())) };
    };
    let lineas = |t: &str| -> Vec<(String, String)> {
        t.lines()
            .filter_map(|l| l.split_once(char::is_whitespace).map(|(n, r)| (n.to_string(), r.split_whitespace().collect::<Vec<_>>().join(" "))))
            .collect()
    };
    let (antes, ahora) = (lineas(viejo), lineas(netlist));
    let mut cambios = Vec::new();
    for (n, r) in &ahora {
        match antes.iter().find(|(m, _)| m == n) {
            None => cambios.push(format!("{n} es nueva: {r}")),
            Some((_, v)) if v != r => cambios.push(format!("{n} cambió de «{v}» a «{r}»")),
            _ => {}
        }
    }
    for (n, v) in &antes {
        if !ahora.iter().any(|(m, _)| m == n) {
            cambios.push(format!("{n} ya no está: {v}"));
        }
    }
    let mut medidas = Vec::new();
    if let (Ok(a), Ok(b)) = (spice::operacion(viejo), spice::operacion(netlist)) {
        let mut comparar = |va: &[(String, f64)], vb: &[(String, f64)], unidad: &str, prefijo: &str| {
            for (n, x) in vb {
                if let Some((_, y)) = va.iter().find(|(m, _)| m == n)
                    && (x - y).abs() > 1e-9_f64.max(1e-3 * y.abs())
                {
                    medidas.push(format!("{prefijo}({n}): {}{unidad} → {}{unidad}", formato(y.abs()), formato(x.abs())));
                }
            }
        };
        comparar(&a.voltajes, &b.voltajes, "V", "V");
        comparar(&a.corrientes, &b.corrientes, "A", "I");
    }
    let quemados = |t: &str| -> Vec<String> {
        spice::revisar(t).map(|v| v.into_iter().filter(|r| r.se_quema).map(|r| r.componente).collect()).unwrap_or_default()
    };
    Ok(json!({
        "comparado_con": nombre,
        "cambios_en_el_circuito": if cambios.is_empty() { vec!["ninguno".to_string()] } else { cambios },
        "medidas_que_cambiaron": medidas,
        "se_quemaban_antes": quemados(viejo),
        "se_queman_ahora": quemados(netlist),
    })
    .to_string())
}

pub(super) fn cambiar_dominio(netlist: &str, args: &Value) -> Result<(String, f64, String), String> {
    let pedido = args["dominio"].as_str().unwrap_or("").trim().to_lowercase();
    let d = match pedido.as_str() {
        "tiempo" | "t" => "tiempo",
        "s" | "laplace" | "frecuencia compleja" => "s",
        "fasores" | "fasor" | "jw" | "jω" => "fasores",
        otro => return Err(format!("no conozco el dominio «{otro}». Usa tiempo, s o fasores")),
    };
    let f = numero(&args["frecuencia_hz"]).unwrap_or(0.0);
    let texto = match d {
        "fasores" => {
            let usada = if f > 0.0 { f } else { 1000.0 };
            let lista = crate::circuito::dominio::fasores_de_texto(netlist, usada)
                .map(|v| v.iter().map(|(n, m, g)| format!("V({n}) = {}", crate::circuito::dominio::polar(*m, *g))).collect::<Vec<_>>().join(", "))
                .unwrap_or_default();
            format!("el lienzo ya está en fasores a {}Hz. {lista}", formato(usada))
        }
        "s" => "el lienzo ya está en s. H(s), polos y ceros se ven en la pestaña Fórmulas".to_string(),
        _ => "el lienzo regresó al dominio del tiempo".to_string(),
    };
    Ok((d.to_string(), f, texto))
}

#[cfg(test)]
mod quitar {
    use crate::circuito::Circuito;

    #[test]
    fn proteger_el_led_aunque_la_resistencia_este_en_un_valor_absurdo() {
        let led = Circuito::ejemplo_led().netlist().texto;
        let mal = super::cambiar_valor(&led, "R1", "2.22237").unwrap();
        let (nueva, texto) = super::evitar_que_se_queme(&mal, "R1", "D1").unwrap();
        assert!(super::medir(&nueva, "I(D1)").unwrap() < 0.02, "{texto}");
    }

    #[test]
    fn si_qwen_pide_cambiar_el_led_se_usa_su_resistencia() {
        let led = Circuito::ejemplo_led().netlist().texto;
        let (nueva, texto) = super::evitar_que_se_queme(&led, "D1", "D1").unwrap();
        assert!(super::medir(&nueva, "I(D1)").unwrap() < 0.02, "{texto}");
        let (nueva, _) = super::ajustar_valor(&led, "D1", "I(D1)", 0.015).unwrap();
        assert!((super::medir(&nueva, "I(D1)").unwrap() - 0.015).abs() < 1e-4);
        let mut red = led.clone();
        let error = super::usar_herramienta(&mut red, &mut None, &[], "cambiar_valor", &serde_json::json!({ "componente": "D1", "valor": "0.24" }));
        assert!(error.contains("evitar_que_se_queme con cambiar R1 y proteger D1"), "{error}");
        let mut red = led.clone();
        let aviso = super::usar_herramienta(&mut red, &mut None, &[], "cambiar_valor", &serde_json::json!({ "componente": "R1", "valor": "12" }));
        assert!(aviso.contains("Para arreglarlo usa evitar_que_se_queme con cambiar R1 y proteger D1"), "{aviso}");
    }

    #[test]
    fn dos_interruptores_y_dos_focos_no_se_pisan() {
        let mut c = Circuito::ejemplo_divisor();
        let mut red = c.netlist().texto;
        for tipo in ["interruptor", "interruptor", "foco", "foco", "potenciometro", "potenciometro"] {
            let nodos = if tipo == "potenciometro" { serde_json::json!(["n1", "0", "n2"]) } else { serde_json::json!(["n1", "n2"]) };
            red = super::agregar_componente(&red, &serde_json::json!({ "tipo": tipo, "nodos": nodos })).unwrap().0;
        }
        c.aplicar(&red);
        for n in ["SW1", "SW2", "LP1", "LP2", "RV1", "RV2"] {
            assert!(c.componentes.iter().any(|k| k.nombre == n), "falta {n}\n{red}");
        }
    }

    #[test]
    fn el_pot_se_mueve_desde_las_herramientas() {
        let mut c = Circuito::ejemplo_potenciometro();
        let pot = c.componentes.iter().find(|k| k.nombre.starts_with("RV")).unwrap().nombre.clone();
        let mut red = c.netlist().texto;
        let texto = super::usar_herramienta(&mut red, &mut None, &[], "cambiar_valor", &serde_json::json!({ "componente": pot, "porcentaje": 30 }));
        assert!(texto.contains("30%"), "{texto}");
        c.aplicar(&red);
        let k = c.componentes.iter().find(|k| k.nombre == pot).unwrap();
        assert!(k.valor.ends_with(" 30"), "{}", k.valor);
        assert!(!c.netlist().texto.contains("99999"), "{}", c.netlist().texto);
    }

    #[test]
    fn quitar_un_componente_lo_borra_del_lienzo() {
        let mut c = Circuito::ejemplo_potenciometro();
        let pot = c.componentes.iter().find(|k| k.nombre.starts_with("RV")).unwrap().nombre.clone();
        let nueva = super::quitar_componente(&c.netlist().texto, &pot).unwrap();
        assert!(!nueva.lines().any(|l| l.starts_with(&pot)), "{nueva}");
        c.aplicar(&nueva);
        assert!(c.componentes.iter().all(|k| k.nombre != pot));
        assert!(!c.netlist().texto.contains(&pot));
        assert!(super::quitar_componente("R1 a b 1k\nR10 b 0 1k", "R1").unwrap().contains("R10 b 0 1k"));
        assert!(super::quitar_componente("R1 a b 1k", "R7").is_err());
        let mut rele = Circuito::de_netlist("V1 n1 0 5\nK1 n1 0 n2 n3 5\nR1 n2 n3 1k").unwrap();
        let sin = super::quitar_componente(&rele.netlist().texto, "K1").unwrap();
        assert!(!sin.lines().any(|l| l.split_whitespace().next().is_some_and(|x| x.to_uppercase().contains("K1"))), "{sin}");
        rele.aplicar(&sin);
        assert!(rele.componentes.iter().all(|k| k.nombre != "K1"));
    }
}

#[cfg(test)]
mod matriz {
    use crate::circuito::Circuito;
    use serde_json::json;

    #[test]
    fn especiales_contra_cada_herramienta() {
        let casos = [
            ("SW1 n2 n3 cerrado", "SW1", "abierto", "interruptor", json!(["n2", "n3"])),
            ("LP1 n2 n3 12 5", "LP1", "12 10", "foco", json!(["n2", "n3"])),
            ("F1 n2 n3 1", "F1", "2", "fusible", json!(["n2", "n3"])),
            ("IN1 n3 1", "IN1", "0", "entrada_logica", json!(["n3"])),
            ("K1 n2 0 n3 0 5", "K1", "12", "rele", json!(["n2", "0", "n3", "0"])),
            ("T1 n2 0 n3 0 2:1", "T1", "4:1", "transformador", json!(["n2", "0", "n3", "0"])),
            ("U1 n2 n3 n4 12", "U1", "15", "amplificador", json!(["n2", "n3", "n4"])),
            ("RV1 n2 0 n3 10k 50", "RV1", "20k 30", "potenciometro", json!(["n2", "0", "n3"])),
            ("CE1 n3 0 100u", "CE1", "220u", "electrolitico", json!(["n3", "0"])),
            ("AM1 n2 n3", "AM1", "", "amperimetro", json!(["n2", "n3"])),
            ("VM1 n3 0", "VM1", "", "voltimetro", json!(["n3", "0"])),
            ("NOT1 n2 n4", "NOT1", "", "not", json!(["n2", "n4"])),
        ];
        let mut fallas = Vec::new();
        for (linea, nombre, valor, tipo, nodos) in casos {
            let base = format!("V1 n1 0 5\nR0 n1 n2 1k\n{linea}\nR9 n3 0 1k\nR8 n4 0 1k");
            let Ok(mut c) = Circuito::de_netlist(&base) else { fallas.push(format!("{nombre}: no arma")); continue };
            let usar = |red: &mut String, h: &str, args: serde_json::Value| super::usar_herramienta(red, &mut None, &[], h, &args);
            if !valor.is_empty() {
                let mut red = c.netlist().texto;
                let r = usar(&mut red, "cambiar_valor", json!({ "componente": nombre, "valor": valor }));
                let mut copia = c.clone();
                copia.aplicar(&red);
                let quedo = copia.componentes.iter().find(|k| k.nombre == nombre).map(|k| k.valor.clone()).unwrap_or_default();
                if quedo == c.componentes.iter().find(|k| k.nombre == nombre).unwrap().valor {
                    fallas.push(format!("{nombre}: cambiar_valor «{valor}» no cambió ({r})"));
                }
                if copia.netlist().texto != red.lines().filter(|l| !l.starts_with("* valor")).collect::<Vec<_>>().join("\n") && !red.contains("* valor") {
                    fallas.push(format!("{nombre}: texto y lienzo no cuadran"));
                }
            }
            let mut red = c.netlist().texto;
            let r = super::agregar_componente(&red, &json!({ "tipo": tipo, "nodos": nodos }));
            match r {
                Ok((nueva, texto)) => {
                    red = nueva;
                    let mut copia = c.clone();
                    let antes = copia.componentes.iter().filter(|k| !matches!(k.tipo, crate::circuito::Tipo::Tierra | crate::circuito::Tipo::Nodo)).count();
                    copia.aplicar(&red);
                    let despues = copia.componentes.iter().filter(|k| !matches!(k.tipo, crate::circuito::Tipo::Tierra | crate::circuito::Tipo::Nodo)).count();
                    if despues != antes + 1 { fallas.push(format!("{nombre}: agregar otro no apareció ({texto})")); }
                    if !matches!(tipo, "entrada_logica" | "amplificador") && crate::circuito::spice::operacion(&copia.netlist().texto).is_err() {
                        fallas.push(format!("{nombre}: con dos no simula"));
                    }
                }
                Err(e) => fallas.push(format!("{nombre}: agregar otro falló {e}")),
            }
            let mut red = c.netlist().texto;
            let r = usar(&mut red, "quitar_componente", json!({ "componente": nombre }));
            c.aplicar(&red);
            if c.componentes.iter().any(|k| k.nombre == nombre) { fallas.push(format!("{nombre}: no se quitó ({r})")); }
            if crate::circuito::spice::operacion(&red).is_err() { fallas.push(format!("{nombre}: tras quitar no simula")); }
        }
        let base = "V1 n1 0 12\nSW1 n1 n2 cerrado\nLP1 n2 n3 12 5\nF1 n3 n4 1\nAM1 n4 n5\nR1 n5 0 10";
        let c = Circuito::de_netlist(base).unwrap();
        let red = c.netlist().texto;
        for (h, args) in [
            ("agregar_componente", json!({ "tipo": "resistencia", "en_paralelo_a": "SW1" })),
            ("agregar_componente", json!({ "tipo": "resistencia", "en_paralelo_a": "LP1" })),
            ("agregar_componente", json!({ "tipo": "resistencia", "en_paralelo_a": "F1" })),
            ("evitar_que_se_queme", json!({ "cambiar": "R1", "proteger": "LP1" })),
            ("evitar_que_se_queme", json!({ "cambiar": "R1", "proteger": "F1" })),
            ("ajustar_valor", json!({ "componente": "R1", "medida": "I(LP1)", "objetivo": "100m" })),
            ("ajustar_valor", json!({ "componente": "R1", "medida": "I(AM1)", "objetivo": "100m" })),
            ("quitar_componente", json!({ "componente": "RLP1" })),
            ("cambiar_valor", json!({ "componente": "RSW1", "valor": "abierto" })),
        ] {
            let mut r = red.clone();
            let t = super::usar_herramienta(&mut r, &mut None, &[], h, &args);
            if (t.starts_with("error") && !t.contains("no se quema")) || t.contains("no encuentro") || t.contains("no existe") {
                fallas.push(format!("{h} {args}: {t}"));
            }
        }
        let fundido = "V1 n1 0 12 AC 1\nRF1 n1 n2 50m\nR1 n2 0 5\n* aguanta RF1 1\n* aguanta R1 10";
        match super::evitar_que_se_queme(fundido, "R1", "F1") {
            Ok((nueva, _)) => {
                let i = super::medir(&nueva, "I(F1)").unwrap();
                if i > 1.0 { fallas.push(format!("el fusible sigue pasando {i} A")); }
            }
            Err(e) => fallas.push(format!("no protegió el fusible: {e}")),
        }
        assert!(fallas.is_empty(), "{}", fallas.join("\n"));
    }
}
