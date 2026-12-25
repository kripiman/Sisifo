//! Regiones y comunas de Chile. `comunas` y `localidades` van separadas por coma.

#[derive(Debug)]
pub(super) struct Region {
    pub(super) nombre: &'static str,
    /// Termino que se envia a LinkedIn.
    pub(super) busqueda: &'static str,
    /// Palabras normalizadas que identifican la region dentro de un texto mas largo.
    pub(super) claves: &'static [&'static str],
    pub(super) romano: &'static str,
    pub(super) comunas: &'static str,
    /// Nombres que usan los avisos y no son el de la comuna.
    pub(super) localidades: &'static str,
}

pub(super) static REGIONES: [Region; 16] = [
    Region {
        nombre: "Arica y Parinacota",
        busqueda: "Arica",
        claves: &["arica"],
        romano: "xv",
        comunas: "Arica,Camarones,Putre,General Lagos",
        localidades: "",
    },
    Region {
        nombre: "Tarapacá",
        busqueda: "Tarapacá",
        claves: &["tarapaca"],
        romano: "i",
        comunas: "Iquique,Alto Hospicio,Pozo Almonte,Camiña,Colchane,Huara,Pica",
        localidades: "",
    },
    Region {
        nombre: "Antofagasta",
        busqueda: "Antofagasta",
        claves: &["antofagasta"],
        romano: "ii",
        comunas: "Antofagasta,Mejillones,Sierra Gorda,Taltal,Calama,Ollagüe,\
            San Pedro de Atacama,Tocopilla,María Elena",
        localidades: "",
    },
    Region {
        nombre: "Atacama",
        busqueda: "Atacama",
        claves: &["atacama"],
        romano: "iii",
        comunas: "Copiapó,Caldera,Tierra Amarilla,Chañaral,Diego de Almagro,Vallenar,\
            Alto del Carmen,Freirina,Huasco",
        localidades: "",
    },
    Region {
        nombre: "Coquimbo",
        busqueda: "Coquimbo",
        claves: &["coquimbo"],
        romano: "iv",
        comunas: "La Serena,Coquimbo,Andacollo,La Higuera,Paihuano,Vicuña,Illapel,Canela,\
            Los Vilos,Salamanca,Ovalle,Combarbalá,Monte Patria,Punitaqui,Río Hurtado",
        localidades: "Paiguano",
    },
    Region {
        nombre: "Valparaíso",
        busqueda: "Valparaíso",
        claves: &["valparaiso"],
        romano: "v",
        comunas: "Valparaíso,Casablanca,Concón,Juan Fernández,Puchuncaví,Quintero,Viña del Mar,\
            Isla de Pascua,Los Andes,Calle Larga,Rinconada,San Esteban,La Ligua,Cabildo,Papudo,\
            Petorca,Zapallar,Quillota,Calera,Hijuelas,La Cruz,Nogales,San Antonio,Algarrobo,\
            Cartagena,El Quisco,El Tabo,Santo Domingo,San Felipe,Catemu,Llaillay,Panquehue,\
            Putaendo,Santa María,Quilpué,Limache,Olmué,Villa Alemana",
        localidades: "La Calera,Viña,Llay-Llay,Llay Llay,Rapa Nui",
    },
    Region {
        nombre: "Metropolitana de Santiago",
        busqueda: "Santiago",
        claves: &["metropolitana", "rm", "r.m"],
        romano: "xiii",
        comunas: "Santiago,Cerrillos,Cerro Navia,Conchalí,El Bosque,Estación Central,Huechuraba,\
            Independencia,La Cisterna,La Florida,La Granja,La Pintana,La Reina,Las Condes,\
            Lo Barnechea,Lo Espejo,Lo Prado,Macul,Maipú,Ñuñoa,Pedro Aguirre Cerda,Peñalolén,\
            Providencia,Pudahuel,Quilicura,Quinta Normal,Recoleta,Renca,San Joaquín,San Miguel,\
            San Ramón,Vitacura,Puente Alto,Pirque,San José de Maipo,Colina,Lampa,Tiltil,\
            San Bernardo,Buin,Calera de Tango,Paine,Melipilla,Alhué,Curacaví,María Pinto,\
            San Pedro,Talagante,El Monte,Isla de Maipo,Padre Hurtado,Peñaflor",
        localidades: "Santiago Centro,Til Til,Til-Til",
    },
    Region {
        nombre: "O'Higgins",
        busqueda: "O'Higgins",
        claves: &["o'higgins", "o higgins", "o’higgins", "ohiggins"],
        romano: "vi",
        comunas: "Rancagua,Codegua,Coinco,Coltauco,Doñihue,Graneros,Las Cabras,Machalí,Malloa,\
            Mostazal,Olivar,Peumo,Pichidegua,Quinta de Tilcoco,Rengo,Requínoa,San Vicente,\
            Pichilemu,La Estrella,Litueche,Marchihue,Navidad,Paredones,San Fernando,Chépica,\
            Chimbarongo,Lolol,Nancagua,Palmilla,Peralillo,Placilla,Pumanque,Santa Cruz",
        localidades: "San Vicente de Tagua Tagua,Marchigüe",
    },
    Region {
        nombre: "Maule",
        busqueda: "Maule",
        claves: &["maule"],
        romano: "vii",
        comunas: "Talca,Constitución,Curepto,Empedrado,Maule,Pelarco,Pencahue,Río Claro,\
            San Clemente,San Rafael,Cauquenes,Chanco,Pelluhue,Curicó,Hualañé,Licantén,Molina,\
            Rauco,Romeral,Sagrada Familia,Teno,Vichuquén,Linares,Colbún,Longaví,Parral,Retiro,\
            San Javier,Villa Alegre,Yerbas Buenas",
        localidades: "",
    },
    Region {
        nombre: "Ñuble",
        busqueda: "Ñuble",
        claves: &["nuble"],
        romano: "xvi",
        comunas: "Chillán,Bulnes,Chillán Viejo,El Carmen,Pemuco,Pinto,Quillón,San Ignacio,Yungay,\
            Quirihue,Cobquecura,Coelemu,Ninhue,Portezuelo,Ránquil,Treguaco,San Carlos,Coihueco,\
            Ñiquén,San Fabián,San Nicolás",
        localidades: "Trehuaco",
    },
    Region {
        nombre: "Biobío",
        busqueda: "Biobío",
        claves: &["biobio", "bio bio", "bio-bio"],
        romano: "viii",
        comunas: "Concepción,Coronel,Chiguayante,Florida,Hualqui,Lota,Penco,San Pedro de la Paz,\
            Santa Juana,Talcahuano,Tomé,Hualpén,Lebu,Arauco,Cañete,Contulmo,Curanilahue,\
            Los Álamos,Tirúa,Los Ángeles,Antuco,Cabrero,Laja,Mulchén,Nacimiento,Negrete,Quilaco,\
            Quilleco,San Rosendo,Santa Bárbara,Tucapel,Yumbel,Alto Biobío",
        localidades: "",
    },
    Region {
        nombre: "La Araucanía",
        busqueda: "La Araucanía",
        claves: &["araucania"],
        romano: "ix",
        comunas: "Temuco,Carahue,Cunco,Curarrehue,Freire,Galvarino,Gorbea,Lautaro,Loncoche,\
            Melipeuco,Nueva Imperial,Padre Las Casas,Perquenco,Pitrufquén,Pucón,Saavedra,\
            Teodoro Schmidt,Toltén,Vilcún,Villarrica,Cholchol,Angol,Collipulli,Curacautín,\
            Ercilla,Lonquimay,Los Sauces,Lumaco,Purén,Renaico,Traiguén,Victoria",
        localidades: "",
    },
    Region {
        nombre: "Los Ríos",
        busqueda: "Los Ríos",
        claves: &["los rios"],
        romano: "xiv",
        comunas: "Valdivia,Corral,Lanco,Los Lagos,Máfil,Mariquina,Paillaco,Panguipulli,La Unión,\
            Futrono,Lago Ranco,Río Bueno",
        localidades: "",
    },
    Region {
        nombre: "Los Lagos",
        busqueda: "Los Lagos",
        claves: &["los lagos"],
        romano: "x",
        comunas: "Puerto Montt,Calbuco,Cochamó,Fresia,Frutillar,Los Muermos,Llanquihue,Maullín,\
            Puerto Varas,Castro,Ancud,Chonchi,Curaco de Vélez,Dalcahue,Puqueldón,Queilén,Quellón,\
            Quemchi,Quinchao,Osorno,Puerto Octay,Purranque,Puyehue,Río Negro,\
            San Juan de la Costa,San Pablo,Chaitén,Futaleufú,Hualaihué,Palena",
        localidades: "Alerce",
    },
    Region {
        nombre: "Aysén",
        busqueda: "Aysén",
        claves: &["aysen", "aisen"],
        romano: "xi",
        comunas: "Coyhaique,Lago Verde,Aysén,Cisnes,Guaitecas,Cochrane,O'Higgins,Tortel,\
            Chile Chico,Río Ibáñez",
        localidades: "Puerto Aysén,Aisén,Puerto Aisén,Coihaique",
    },
    Region {
        nombre: "Magallanes",
        busqueda: "Magallanes",
        claves: &["magallanes"],
        romano: "xii",
        comunas: "Punta Arenas,Laguna Blanca,Río Verde,San Gregorio,Cabo de Hornos,Antártica,\
            Porvenir,Primavera,Timaukel,Natales,Torres del Paine",
        localidades: "Puerto Natales,Puerto Williams",
    },
];
