//! Formula search gates: `FormulaIndex::search` equals a brute-force oracle that
//! has its own parser and its own class lists, malformed queries are refused at the
//! right byte, and known molecules have their published formulas.

use mossflux_substruct::formula::MAX_FORMULA_COUNT;
use mossflux_substruct::{
    parse_smiles, props, FormulaCounts, FormulaError, FormulaIndex, FormulaQuery, MolGraph,
    MolGraphBuilder,
};
use std::collections::HashSet;

/// Drugs, metabolites, reagents, salts and inorganics, one SMILES per line.
const CORPUS: &str = r"
CC(=O)Oc1ccccc1C(=O)O
CC(=O)Nc1ccc(O)cc1
CC(C)Cc1ccc(cc1)C(C)C(=O)O
COc1ccc2cc(ccc2c1)C(C)C(=O)O
Cn1cnc2c1c(=O)n(C)c(=O)n2C
Cn1c(=O)c2[nH]cnc2n(C)c1=O
Cn1cnc2c1c(=O)[nH]c(=O)n2C
CN1CCCC1c1cccnc1
CN(C)CCc1c[nH]c2ccccc12
NCCc1c[nH]c2ccc(O)cc12
CC(=O)NCCc1c[nH]c2ccc(OC)cc12
NCCc1ccc(O)c(O)c1
CNCC(O)c1ccc(O)c(O)c1
NCC(O)c1ccc(O)c(O)c1
CC(N)Cc1ccccc1
CNC(C)Cc1ccccc1
CNC(C)C(O)c1ccccc1
NCCc1c[nH]cn1
NCCc1ccccc1
CN1C(=O)CN=C(c2ccccc2)c2cc(Cl)ccc12
OC1N=C(c2ccccc2Cl)c2cc(Cl)ccc2NC1=O
O=C1CN=C(c2ccccc2)c2cc(Cl)ccc2N1
Cc1nnc2n1-c1ccc(Cl)cc1C(c1ccccc1)=NC2
O=C1CN=C(c2ccccc2F)c2cc(ccc2N1)[N+](=O)[O-]
CNCCC(Oc1ccc(cc1)C(F)(F)F)c1ccccc1
CNC1CCC(c2ccc(Cl)c(Cl)c2)c2ccccc12
CN(C)CCCC1(OCc2cc(ccc12)C#N)c1ccc(F)cc1
Fc1ccc(cc1)C1CCNCC1COc1ccc2OCOc2c1
COc1ccc(cc1)C(CN(C)C)C1(O)CCCCC1
CC(NC(C)(C)C)C(=O)c1cccc(Cl)c1
CN(C)CCCN1c2ccccc2CCc2ccccc12
CN(C)CCC=C1c2ccccc2CCc2ccccc12
CN(C)CCCN1c2ccccc2Sc2ccc(Cl)cc12
OCCN1CCN(CC1)CCCN1c2ccccc2Sc2ccc(cc12)C(F)(F)F
OC1(CCN(CCCC(=O)c2ccc(F)cc2)CC1)c1ccc(Cl)cc1
CN1CCN(CC1)C1=Nc2cc(Cl)ccc2Nc2ccccc12
Cc1cc2c(s1)Nc1ccccc1N=C2N1CCN(C)CC1
Cc1c(CCN2CCC(CC2)c2noc3cc(F)ccc23)c(=O)n2CCCCc2n1
Clc1cccc(N2CCN(CCCCOc3ccc4CCC(=O)Nc4c3)CC2)c1Cl
CC(C)NCC(O)COc1cccc2ccccc12
CC(C)NCC(O)COc1ccc(CC(N)=O)cc1
COCCc1ccc(OCC(O)CNC(C)C)cc1
CC(C)NCC(O)c1ccc(NS(C)(=O)=O)cc1
CC(C)(C)NCC(O)c1ccc(O)c(CO)c1
CC(C)(C)NCC(O)COc1nsnc1N1CCOCC1
COC(=O)C1=C(C)NC(C)=C(C1c1ccccc1[N+](=O)[O-])C(=O)OC
CCOC(=O)C1=C(COCCN)NC(C)=C(C1c1ccccc1Cl)C(=O)OC
COc1ccc(CCN(C)CCCC(C#N)(C(C)C)c2ccc(OC)c(OC)c2)cc1OC
CC(CS)C(=O)N1CCCC1C(=O)O
CCOC(=O)C(CCc1ccccc1)NC(C)C(=O)N1CCCC1C(=O)O
NCCCCC(NC(CCc1ccccc1)C(=O)O)C(=O)N1CCCC1C(=O)O
CCCCc1nc(Cl)c(CO)n1Cc1ccc(cc1)-c1ccccc1-c1nnn[nH]1
CCCCC(=O)N(Cc1ccc(cc1)-c1ccccc1-c1nnn[nH]1)C(C(C)C)C(=O)O
NS(=O)(=O)c1cc(C(=O)O)c(NCc2ccco2)cc1Cl
NS(=O)(=O)c1cc2c(cc1Cl)NCNS2(=O)=O
NS(=O)(=O)c1cc2C(=O)NN(C(=O)c2cc1Cl)c1ccccc1
CC(=O)Nc1nnc(s1)S(N)(=O)=O
CN(C)C(=N)NC(N)=N
CN(C)C(=N)NC(N)=N.Cl
CC(=O)CC(c1ccccc1)c1c(O)c2ccccc2oc1=O
CC(C)c1c(C(=O)Nc2ccccc2)c(-c2ccccc2)c(-c2ccc(F)cc2)n1CCC(O)CC(O)CC(=O)O
CCC(C)(C)C(=O)OC1CC(C)C=C2C=CC(C)C(CCC3CC(O)CC(=O)O3)C12
COC(=O)C(c1ccccc1Cl)N1CCc2sccc2C1
COc1ccc2[nH]c(nc2c1)S(=O)Cc1ncc(C)c(OC)c1C
CNC(NCCSCc1ccc(CN(C)C)o1)=C[N+](=O)[O-]
CN=C(NCCSCc1nc[nH]c1C)NC#N
NC(N)=Nc1nc(CSCCC(N)=NS(N)(=O)=O)cs1
CCOC(=O)N1CCC(=C2c3ccc(Cl)cc3CCc3cccnc23)CC1
OCCOCCN1CCN(CC1)C(c1ccccc1)c1ccc(Cl)cc1
OC(=O)COCCN1CCN(CC1)C(c1ccccc1)c1ccc(Cl)cc1
CN(C)CCOC(c1ccccc1)c1ccccc1
CC(C)(C(=O)O)c1ccc(cc1)C(O)CCCN1CCC(CC1)C(O)(c1ccccc1)c1ccccc1
CC1(C)SC2C(NC(=O)Cc3ccccc3)C(=O)N2C1C(=O)O
CC1(C)SC2C(NC(=O)C(N)c3ccccc3)C(=O)N2C1C(=O)O
CC1(C)SC2C(NC(=O)C(N)c3ccc(O)cc3)C(=O)N2C1C(=O)O
CC1=C(N2C(SC1)C(NC(=O)C(N)c1ccccc1)C2=O)C(=O)O
OC(=O)c1cn(C2CC2)c2cc(N3CCNCC3)c(F)cc2c1=O
CCn1cc(C(=O)O)c(=O)c2cc(F)c(cc12)N1CCNCC1
CC1COc2c(N3CCN(C)CC3)c(F)cc3c(=O)c(cn1c23)C(=O)O
Cc1cc(NS(=O)(=O)c2ccc(N)cc2)no1
COc1cc(Cc2cnc(N)nc2N)cc(OC)c1OC
Cc1ncc([N+](=O)[O-])n1CCO
NNC(=O)c1ccncc1
NC(=O)c1cnccn1
CCC(CO)NCCNC(CC)CO
OC(Cn1cncn1)(Cn1cncn1)c1ccc(F)cc1F
Clc1ccccc1C(c1ccccc1)(c1ccccc1)n1ccnc1
CC(=O)NCC1CN(C(=O)O1)c1ccc(N2CCOCC2)c(F)c1
OCC(NC(=O)C(Cl)Cl)C(O)c1ccc(cc1)[N+](=O)[O-]
Nc1nc2n(COCCO)cnc2c(=O)[nH]1
Nc1nc2n(COC(CO)CO)cnc2c(=O)[nH]1
Cc1cn(C2CC(N=[N+]=[N-])C(CO)O2)c(=O)[nH]c1=O
Nc1ccn(C2CSC(CO)O2)c(=O)n1
CCOC(=O)C1=CC(OC(CC)CC)C(NC(C)=O)C(N)C1
NC(=O)c1ncn(n1)C1OC(CO)C(O)C1O
Nc1nc(=O)[nH]cc1F
O=c1[nH]cc(F)c(=O)[nH]1
OC(=O)C(Cc1ccccc1)N
CN(Cc1cnc2nc(N)nc(N)c2n1)c1ccc(cc1)C(=O)NC(CCC(=O)O)C(=O)O
ClCCN(CCCl)P1(=O)NCCCO1
OC(=O)CCCc1ccc(cc1)N(CCCl)CCCl
CN(N=O)C(=O)NC1C(O)OC(CO)C(O)C1O
ClCCNC(=O)N(CCCl)N=O
COc1cc2ncnc(Nc3ccc(F)c(Cl)c3)c2cc1OCCCN1CCOCC1
COCCOc1cc2ncnc(Nc3cccc(c3)C#C)c2cc1OCCOC
Cc1ccc(NC(=O)c2ccc(CN3CCN(C)CC3)cc2)cc1Nc1nccc(n1)-c1cccnc1
CNC(=O)c1cc(Oc2ccc(NC(=O)Nc3ccc(Cl)c(c3)C(F)(F)F)cc2)ccn1
Cc1ccc(cc1)-c1cc(nn1-c1ccc(cc1)S(N)(=O)=O)C(F)(F)F
CS(=O)(=O)c1ccc(cc1)C1=C(C(=O)OC1)c1ccccc1
OC(=O)Cc1ccccc1Nc1c(Cl)cccc1Cl
COc1ccc2n(C(=O)c3ccc(Cl)cc3)c(C)c(CC(=O)O)c2c1
Cc1ccc(cc1)C(=O)c1ccc(CC(=O)O)n1C
CN1C(C(=O)Nc2ccccn2)=C(O)c2ccccc2S1(=O)=O
CN1CCC23C4Oc5c(O)ccc(CC1C2C=CC4O)c35
COc1ccc2CC3N(C)CCC45C(Oc1c24)C(O)C=CC35
CCC(=O)N(c1ccccc1)C1CCN(CCc2ccccc2)CC1
CCC(=O)C(CC(C)N(C)C)(c1ccccc1)c1ccccc1
COC(=O)C1C(OC(=O)c2ccccc2)CC2CCC1N2C
CNC1(CCCCC1=O)c1ccccc1Cl
CC(C)c1cccc(C(C)C)c1O
CCC1(C(=O)NC(=O)NC1=O)c1ccccc1
O=C1NC(=O)C(N1)(c1ccccc1)c1ccccc1
NC(=O)N1c2ccccc2C=Cc2ccccc12
CCCC(CCC)C(=O)O
NCC1(CC(=O)O)CCCCC1
CC(C)CC(CN)CC(=O)O
Nc1nnc(c(N)n1)-c1cccc(Cl)c1Cl
CCC(C(N)=O)N1CCCC1=O
CCN(CC)CC(=O)Nc1c(C)cccc1C
CCN(CC)CCOC(=O)c1ccc(N)cc1
CCOC(=O)c1ccc(N)cc1
CCN(CC)CCNC(=O)c1cc(Cl)c(N)cc1OC
CC12CCC3C(CCC4=CC(=O)CCC34C)C1CCC2O
CC12CCC3c4ccc(O)cc4CCC3C1CCC2O
CC(=O)C1CCC2C3CCC4=CC(=O)CCC4(C)C3CCC12C
CC12CCC(=O)C=C1CCC1C2C(O)CC2(C)C1CCC2(O)C(=O)CO
CC1CC2C3CCC4=CC(=O)C=CC4(C)C3(F)C(O)CC2(C)C1(O)C(=O)CO
CC(C)CCCC(C)C1CCC2C3CC=C4CC(O)CCC4(C)C3CCC12C
CC12CCC3c4ccc(O)cc4CCC3C1CCC2(O)C#C
NC(Cc1cc(I)c(Oc2cc(I)c(O)c(I)c2)c(I)c1)C(=O)O
NC(Cc1cc(I)c(Oc2ccc(O)c(I)c2)c(I)c1)C(=O)O
CCCCc1oc2ccccc2c1C(=O)c1cc(I)c(OCCN(CC)CC)c(I)c1
CCn1cnc2c1c(=O)[nH]c(=O)n2C
CCCc1nn(C)c2c1[nH]c(nc2=O)-c1cc(ccc1OCC)S(=O)(=O)N1CCN(C)CC1
CC(C)(C)NC(=O)C1CCC2C3CCC4NC(=O)C=CC4(C)C3CCC12C
OC(=O)C1CCCN1
NCC(=O)O
CC(N)C(=O)O
CC(C)C(N)C(=O)O
CC(C)CC(N)C(=O)O
CCC(C)C(N)C(=O)O
OCC(N)C(=O)O
CC(O)C(N)C(=O)O
NC(CS)C(=O)O
CSCCC(N)C(=O)O
NC(CC(N)=O)C(=O)O
NC(CCC(N)=O)C(=O)O
NC(CC(=O)O)C(=O)O
NC(CCC(=O)O)C(=O)O
NCCCCC(N)C(=O)O
NC(CCCNC(N)=N)C(=O)O
NC(Cc1c[nH]cn1)C(=O)O
NC(Cc1ccc(O)cc1)C(=O)O
NC(Cc1c[nH]c2ccccc12)C(=O)O
NC(C[SeH])C(=O)O
C[Se]CCC(N)C(=O)O
NC(CSSCC(N)C(=O)O)C(=O)O
Nc1ncnc2[nH]cnc12
Nc1nc2[nH]cnc2c(=O)[nH]1
Nc1cc[nH]c(=O)n1
Cc1c[nH]c(=O)[nH]c1=O
O=c1cc[nH]c(=O)[nH]1
Nc1ncnc2n(cnc12)C1OC(CO)C(O)C1O
Nc1ncnc2n(cnc12)C1OC(COP(=O)(O)OP(=O)(O)OP(=O)(O)O)C(O)C1O
OCC1OC(O)C(O)C(O)C1O
OCC1OC(OC2(CO)OC(CO)C(O)C2O)C(O)C(O)C1O
OCC(O)C1OC(=O)C(O)=C1O
OCC(O)C(O)C(O)C(O)CO
CC(O)C(=O)O
CC(=O)C(=O)O
OC(=O)CC(O)(CC(=O)O)C(=O)O
OC(=O)CCC(=O)O
OC(=O)C=CC(=O)O
OC(=O)C(O)C(O)C(=O)O
OC(=O)C(=O)O
NC(N)=O
NC(N)=S
CN(C)CC(=O)O
C[N+](C)(C)CCO
C[N+](C)(C)CC(=O)[O-]
CC(=O)OCC[N+](C)(C)C
CC(=O)OCC[N+](C)(C)C.[Cl-]
C[N+](C)(C)CC(O)CC(=O)[O-]
Cc1ncc(CO)c(CO)c1O
Cc1ncc(COP(=O)(O)O)c(C=O)c1O
Cc1ncc(C[n+]2csc(CCO)c2C)c(N)n1
OC(=O)c1cccnc1
NC(=O)c1cccnc1
OC(=O)CCCCC1SCC2NC(=O)NC12
C
CC
CCC
CCCC
CC(C)C
CCCCCC
CCCCCCCCCCCCCCCC
C=C
C#C
C=CC=C
C1CC1
C1CCCCC1
c1ccccc1
C1=CC=CC=C1
Cc1ccccc1
Cc1ccccc1C
Cc1cccc(C)c1
Cc1ccc(C)cc1
CCc1ccccc1
C=Cc1ccccc1
c1ccc2ccccc2c1
c1ccc2cc3ccccc3cc2c1
c1ccc(cc1)-c1ccccc1
c1ccncc1
c1cc[nH]c1
c1ccoc1
c1ccsc1
c1c[nH]cn1
c1cscn1
c1ncncn1
c1ccc2[nH]ccc2c1
c1ccc2ncccc2c1
CO
CCO
CC(C)O
CCCCO
OCCO
OCC(O)CO
Oc1ccccc1
Oc1ccc(O)cc1
COc1ccccc1
C=O
CC=O
CC(C)=O
O=Cc1ccccc1
CCOCC
C1CCOC1
C1COCCO1
COC(C)(C)C
OC=O
CC(=O)O
OC(=O)c1ccccc1
CCOC(C)=O
CC(=O)OC(C)=O
CN
CNC
CN(C)C
CCN(CC)CC
Nc1ccccc1
C1CCNCC1
C1CNCCN1
C1COCCN1
CC#N
C#N
CN(C)C=O
CC(=O)N(C)C
C[N+](=O)[O-]
[O-][N+](=O)c1ccccc1
Cc1c(cc(cc1[N+](=O)[O-])[N+](=O)[O-])[N+](=O)[O-]
CS(C)=O
CS
CSC
CSSC
CS(=O)(=O)O
Cc1ccc(cc1)S(=O)(=O)O
FC(F)(F)C(=O)O
FC(F)(F)CO
FC(F)(F)C(Cl)Br
FC(F)OC(Cl)C(F)(F)F
FC(F)(F)C(OCF)C(F)(F)F
ClCCl
ClC(Cl)Cl
ClC(Cl)(Cl)Cl
FC(F)(Cl)Cl
FC(Cl)Cl
FC(Cl)(Cl)Cl
BrC(Cl)Cl
CCl
CBr
CI
IC(I)I
BrCCBr
Clc1ccccc1
Brc1ccccc1
Ic1ccccc1
Fc1ccccc1
Fc1c(F)c(F)c(F)c(F)c1F
Clc1ccc(cc1)C(c1ccc(Cl)cc1)C(Cl)(Cl)Cl
Clc1cc2Oc3cc(Cl)c(Cl)cc3Oc2cc1Cl
Oc1c(Cl)cc(Cl)cc1Cl
OC(=O)COc1ccc(Cl)cc1Cl
OC(=O)CNCP(=O)(O)O
CCOP(=S)(OCC)Oc1ccc(cc1)[N+](=O)[O-]
CC(C)OP(C)(=O)F
OP(=O)(O)O
CP(C)C
c1ccc(cc1)P(c1ccccc1)c1ccccc1
OB(O)c1ccccc1
CC1(C)OB(OC1(C)C)c1ccccc1
CC(C)CC(NC(=O)C(Cc1ccccc1)NC(=O)c1cnccn1)B(O)O
C[Si](C)(C)C
C[Si](C)(C)Cl
CC(C)(C)[Si](C)(C)OCc1ccccc1
O
[OH2]
[H]O[H]
[H][H]
[HH]
[H]C([H])([H])[H]
[2H]O[2H]
[2H]C(Cl)(Cl)Cl
[13CH4]
[H+]
[OH-]
[NH4+]
[NH4+].[Cl-]
N
Cl
Br
F
S
OO
O=C=O
[C-]#[O+]
O=S=O
OS(=O)(=O)O
O[N+](=O)[O-]
[O][O]
N#N
ClCl
BrBr
II
[He]
[Xe]
F[Xe]F
[Na+].[Cl-]
[K+].[Br-]
[Na+].[I-]
[Li+].[OH-]
[Li+].[Li+].[O-]C([O-])=O
[Na+].OC([O-])=O
[Ca+2].[Cl-].[Cl-]
[Ca+2].[O-]C([O-])=O
[Mg+2].[O-]S([O-])(=O)=O
[Zn+2].CC([O-])=O.CC([O-])=O
[Fe+2].[O-]S([O-])(=O)=O
[Fe+3].[Cl-].[Cl-].[Cl-]
[Fe+2].[O-]C(=O)C=CC([O-])=O
[Cu+2].[O-]S([O-])(=O)=O
[Ag+].[O-][N+]([O-])=O
[Na+].CC(=O)[O-]
[Na+].[O-]C(=O)c1ccccc1
[Na+].[O-]C(=O)Cc1ccccc1Nc1c(Cl)cccc1Cl
[Na+].CC(C(=O)[O-])c1ccc2cc(OC)ccc2c1
[K+].CC1(C)SC2C(NC(=O)Cc3ccccc3)C(=O)N2C1C([O-])=O
[K+].[O-][Mn](=O)(=O)=O
[Na+].[Na+].[O-][Cr](=O)(=O)O[Cr]([O-])(=O)=O
[NH3][Pt]([NH3])(Cl)Cl
N[Pt](N)(Cl)Cl
C[Hg]C
CC[Pb](CC)(CC)CC
CCCC[Sn](Cl)(CCCC)CCCC
O=[As]O[As]=O
C[As](C)(=O)O
[Ti+4].[Cl-].[Cl-].[Cl-].[Cl-]
O=[Ti]=O
[Al+3].[OH-].[OH-].[OH-]
Cl[Al](Cl)Cl
O=[U]=O
[Gd+3]
[Co+2].[Cl-].[Cl-]
[Fe+2].c1cc[cH-]c1.c1cc[cH-]c1
[Au]
[At]
[Po]
[Ge]
O=[Se]=O
C[Te]C
CNC(C)C(O)c1ccccc1.Cl
CN(C)CCOC(c1ccccc1)c1ccccc1.Cl
CC(C)NCC(O)COc1cccc2ccccc12.Cl
CNCCC(Oc1ccc(cc1)C(F)(F)F)c1ccccc1.Cl
COc1ccc2[nH]cc(CCN)c2c1.OC(=O)C=CC(=O)O
CS(O)(=O)=O.Cc1ccc(NC(=O)c2ccc(CN3CCN(C)CC3)cc2)cc1Nc1nccc(n1)-c1cccnc1
[*]c1ccccc1
[*]C(=O)O
";

fn corpus() -> Vec<MolGraph> {
    let lines: Vec<&str> = CORPUS.lines().filter(|l| !l.is_empty()).collect();
    let distinct: HashSet<&str> = lines.iter().copied().collect();
    assert_eq!(distinct.len(), lines.len(), "a corpus line is repeated");
    assert!(lines.len() >= 300, "corpus has {} rows", lines.len());
    lines
        .iter()
        .map(|s| parse_smiles(s).unwrap_or_else(|e| panic!("{s}: {e}")))
        .collect()
}

// ---------------------------------------------------------------------------
// The oracle: split the query at upper-case letters, sum counts atom by atom
// ---------------------------------------------------------------------------

/// Atomic numbers of the metals, written out as the positive list.
fn is_metal(z: u8) -> bool {
    [
        3..=4,
        11..=13,
        19..=32,
        37..=51,
        55..=84,
        87..=116, // groups 17 and 18 follow
    ]
    .iter()
    .any(|r| r.contains(&z))
}

fn oracle_covers(symbol: &str, z: u8) -> bool {
    match symbol {
        "X" => ["F", "Cl", "Br", "I", "At"].contains(&props::symbol(z)),
        "Q" => z != 1 && z != 6,
        "M" => is_metal(z),
        _ => z != 0 && props::symbol(z) == symbol,
    }
}

fn oracle_count_ok(count: &str, n: u64) -> bool {
    let int = |s: &str| s.parse::<u64>().unwrap();
    if count.is_empty() {
        n == 1
    } else if count == "*" {
        true
    } else if let Some(bound) = count.strip_prefix('<') {
        n < int(bound)
    } else if let Some(bound) = count.strip_prefix('>') {
        n > int(bound)
    } else if let Some((low, high)) = count.split_once('-') {
        int(low) <= n && n <= int(high)
    } else {
        n == int(count)
    }
}

/// One query as the oracle reads it: for each term the atomic numbers to add up and
/// the count text.
struct Oracle {
    terms: Vec<(Vec<u8>, String)>,
}

impl Oracle {
    /// Only for well-formed queries.
    fn new(query: &str) -> Self {
        let mut written: Vec<(String, String)> = Vec::new();
        for ch in query.chars() {
            if ch.is_ascii_uppercase() {
                written.push((ch.to_string(), String::new()));
            } else if ch.is_ascii_lowercase() {
                written.last_mut().unwrap().0.push(ch);
            } else {
                written.last_mut().unwrap().1.push(ch);
            }
        }
        if !written.iter().any(|(s, _)| s == "R") {
            written.push(("R".to_string(), "0".to_string()));
        }
        let named = |z: u8| written.iter().any(|(s, _)| s != "R" && oracle_covers(s, z));
        let members = |symbol: &str| -> Vec<u8> {
            (0..=u8::MAX)
                .filter(|&z| match symbol {
                    "R" => !named(z),
                    _ => oracle_covers(symbol, z),
                })
                .collect()
        };
        let terms = written
            .iter()
            .map(|(symbol, count)| (members(symbol), count.clone()))
            .collect();
        Oracle { terms }
    }

    fn matches(&self, counts: &FormulaCounts) -> bool {
        self.terms.iter().all(|(members, count)| {
            let n = members.iter().map(|&z| u64::from(counts.get(z))).sum();
            oracle_count_ok(count, n)
        })
    }
}

struct Fixture {
    counts: Vec<FormulaCounts>,
    index: FormulaIndex,
}

impl Fixture {
    fn new() -> Self {
        let mols = corpus();
        Fixture {
            counts: mols.iter().map(FormulaCounts::of).collect(),
            index: FormulaIndex::from_graphs(&mols),
        }
    }

    /// Asserts index == oracle == `matches` for one query, and returns the hits.
    fn check(&self, query: &str) -> Vec<u32> {
        let parsed = FormulaQuery::parse(query).unwrap_or_else(|e| panic!("{query}: {e}"));
        let oracle = Oracle::new(query);
        let expected: Vec<u32> = (0..self.counts.len() as u32)
            .filter(|&r| oracle.matches(&self.counts[r as usize]))
            .collect();
        assert_eq!(self.index.search(&parsed), expected, "search({query})");
        for (row, counts) in self.counts.iter().enumerate() {
            let want = expected.binary_search(&(row as u32)).is_ok();
            assert_eq!(parsed.matches(counts), want, "matches({query}), row {row}");
        }
        expected
    }
}

#[test]
fn search_equals_oracle_on_the_battery() {
    let f = Fixture::new();
    // Every one of these has at least one hit and at least one miss.
    let battery = [
        "C6H6",
        "H6C6",
        "C9H8O4",
        "C8H10N4O2",
        "H2O",
        "CH4",
        "C8H10",
        "C6H*",
        "C*H*",
        "C*H*O*",
        "C*H*O*N*",
        "C*H*O0N0S0",
        "C6R*",
        "C6H*R*",
        "C1-3H*O<3",
        "C10-20H*N1-3O<6",
        "C10-20H*N1-3O<6R*",
        "C>20H*R*",
        "C>10H>20R*",
        "O2-6R*",
        "O<6C*H*",
        "O>2R*",
        "O3R*",
        "OR*",
        "O0R*",
        "ClR*",
        "Cl2R*",
        "Cl2-3C*H*R*",
        "X2R*",
        "X>0R*",
        "X0R*",
        "X3C*H*",
        "CHCl2X2-3R*",
        "CHCl3X3",
        "ClX2R*",
        "FX4R*",
        "Q0C*H*",
        "Q3C*H*",
        "Q<2R*",
        "QX",
        "QXR*",
        "C*H*N*Q4",
        "MR*",
        "M2R*",
        "M>0C*H*R*",
        "MX2",
        "MX<5",
        "MQ*",
        "NaCl",
        "Na<2M>0R*",
        "FeR*",
        "Fe0-1M1R*",
        "PtN2H*X2",
        "CO",
        "CoX2",
        "C2H*R1",
        "C2R<8",
        "C*H*R0",
        "C*H*R3",
        "C*H*N*O*R1-2",
        "H2",
        "H*",
        "H0R*",
        "H1R*",
        "S1-2N>0R*",
        "SiR*",
        "SeR*",
        "I>2R*",
        "Br0-1Cl1F3H*C*R*",
        "PO4H*R*",
        "R3",
        "R1",
        "C06H006",
    ];
    let vacuous: Vec<(&str, usize)> = battery
        .iter()
        .map(|&query| (query, f.check(query).len()))
        .filter(|&(_, hits)| hits == 0 || hits == f.index.len())
        .collect();
    assert!(vacuous.is_empty(), "no hit or no miss: {vacuous:?}");
    for everything in ["R*", "C*R*", "Q*C*H*", "O<65535R*", "O0-65535R*"] {
        assert_eq!(f.check(everything).len(), f.index.len(), "{everything}");
    }
    for nothing in ["C65535", "O>65535R*", "Q2X3R*", "Q*C*H*R1", "O0"] {
        assert!(f.check(nothing).is_empty(), "{nothing}");
    }
}

#[test]
fn search_equals_oracle_on_every_term_shape() {
    let f = Fixture::new();
    let symbols = ["C", "H", "N", "O", "Cl", "Na", "X", "Q", "M", "R"];
    let counts = ["", "0", "2", "1-3", "<2", ">1", "*"];
    for (i, a) in symbols.iter().enumerate() {
        for ca in counts {
            f.check(&format!("{a}{ca}"));
            for b in &symbols[i + 1..] {
                for cb in counts {
                    f.check(&format!("{a}{ca}{b}{cb}"));
                    if *a != "R" && *b != "R" {
                        f.check(&format!("{b}{cb}{a}{ca}R*"));
                    }
                }
            }
        }
    }
}

#[test]
fn every_molecule_is_found_by_its_own_formula() {
    let f = Fixture::new();
    for (row, counts) in f.counts.iter().enumerate() {
        if counts.get(0) > 0 {
            continue; // A wildcard atom has no symbol to write.
        }
        let term = |(z, n): (u8, u32)| format!("{}{n}", props::symbol(z));
        let exact: String = counts.iter().map(term).collect();
        let heavy: String = counts.iter().filter(|&(z, _)| z != 1).map(term).collect();
        for query in [exact, format!("{heavy}H*"), format!("{heavy}R*")] {
            assert!(f.check(&query).contains(&(row as u32)), "{query} row {row}");
        }
    }
}

// ---------------------------------------------------------------------------
// Counts
// ---------------------------------------------------------------------------

fn counts_of(smiles: &str) -> FormulaCounts {
    FormulaCounts::of(&parse_smiles(smiles).unwrap())
}

/// The query matches the molecule on its own, by `matches` and by `search`.
fn hit(query: &str, smiles: &str) -> bool {
    let mol = parse_smiles(smiles).unwrap();
    let parsed = FormulaQuery::parse(query).unwrap_or_else(|e| panic!("{query}: {e}"));
    let direct = parsed.matches(&FormulaCounts::of(&mol));
    let found = FormulaIndex::from_graphs([&mol]).search(&parsed) == [0];
    assert_eq!(direct, found, "{query} on {smiles}");
    direct
}

#[test]
fn known_formulas() {
    // Published formulas, not read back from the code.
    for (smiles, formula, terms) in [
        ("CC(=O)Oc1ccccc1C(=O)O", "C9H8O4", "C9H8O4"),
        ("Cn1cnc2c1c(=O)n(C)c(=O)n2C", "C8H10N4O2", "C8H10N4O2"),
        ("CC(C)Cc1ccc(cc1)C(C)C(=O)O", "C13H18O2", "C13H18O2"),
        (
            "CN1C(=O)CN=C(c2ccccc2)c2cc(Cl)ccc12",
            "C16H13ClN2O",
            "C16H13ClN2O",
        ),
        ("CC(=O)[O-]", "C2H3O2-", "C2H3O2"),
        ("[H]O[H]", "H2O", "H2O"),
        ("[2H]O[2H]", "H2O", "H2O"),
        ("[HH]", "H2", "H2"),
        ("[Na+].[Cl-]", "ClNa", "NaCl"),
        ("[Fe+2].[O-]S([O-])(=O)=O", "FeO4S", "FeSO4"),
    ] {
        assert_eq!(props::formula(&parse_smiles(smiles).unwrap()), formula);
        assert!(hit(terms, smiles), "{terms} on {smiles}");
    }
}

#[test]
fn counts_agree_with_the_formula_property() {
    for mol in corpus() {
        let counts = FormulaCounts::of(&mol);
        let formula = props::formula(&mol);
        // Hill order, rebuilt from the counts. The charge suffix is dropped.
        let mut parts: Vec<(u8, &str, u32)> = counts
            .iter()
            .filter(|&(z, _)| z != 0)
            .map(|(z, n)| {
                let rank = match z {
                    6 => 0,
                    1 if counts.get(6) > 0 => 1,
                    _ => 2,
                };
                (rank, props::symbol(z), n)
            })
            .collect();
        parts.sort_unstable();
        let rebuilt: String = parts
            .iter()
            .map(|&(_, s, n)| match n {
                1 => s.to_string(),
                _ => format!("{s}{n}"),
            })
            .collect();
        let charge: i32 = mol.charge.iter().map(|&c| i32::from(c)).sum();
        let suffix = match charge {
            0 => String::new(),
            1 => "+".to_string(),
            -1 => "-".to_string(),
            c if c > 0 => format!("{c}+"),
            c => format!("{}-", -c),
        };
        assert_eq!(formula, rebuilt + &suffix);
    }
}

#[test]
fn hydrogen_spelling_does_not_change_the_counts() {
    assert_eq!(counts_of("C"), counts_of("[H]C([H])([H])[H]"));
    assert_eq!(counts_of("C"), counts_of("[CH4]"));
    assert_eq!(counts_of("c1ccccc1"), counts_of("C1=CC=CC=C1"));
    let water: Vec<(u8, u32)> = counts_of("O").iter().collect();
    assert_eq!(water, [(1, 2), (8, 1)]);
}

#[test]
fn counts_above_u16_are_exact() {
    // 300 atoms with 255 hydrogens each: 76,500 H, past every u16.
    let mut b = MolGraphBuilder::new();
    for _ in 0..300 {
        b.add_atom(6, 0, 255, 0);
    }
    let mol = b.finish();
    assert_eq!(FormulaCounts::of(&mol).get(1), 76_500);
    let index = FormulaIndex::from_graphs([&mol]);
    let search = |q: &str| index.search(&FormulaQuery::parse(q).unwrap());
    assert_eq!(search("C300H>65535"), [0]);
    assert_eq!(search("C300H*"), [0]);
    assert!(search("C300H65535").is_empty());
    assert!(search("C300H10964").is_empty()); // 76,500 mod 65,536
    assert!(search("C300H0-65535").is_empty());
}

// ---------------------------------------------------------------------------
// Semantics, stated by hand
// ---------------------------------------------------------------------------

#[test]
fn count_forms() {
    // Ozone-like chains of n oxygens, with the hydrogens left open.
    let oxygens = |n: usize| "O".repeat(n);
    let accepted = |term: &str| -> Vec<usize> {
        (1..=8)
            .filter(|&n| hit(&format!("{term}H*"), &oxygens(n)))
            .collect()
    };
    assert_eq!(accepted("O"), [1]);
    assert_eq!(accepted("O1"), [1]);
    assert_eq!(accepted("O3"), [3]);
    assert_eq!(accepted("O2-6"), [2, 3, 4, 5, 6]);
    assert_eq!(accepted("O4-4"), [4]);
    assert_eq!(accepted("O<6"), [1, 2, 3, 4, 5]);
    assert_eq!(accepted("O>2"), [3, 4, 5, 6, 7, 8]);
    assert_eq!(accepted("O*"), [1, 2, 3, 4, 5, 6, 7, 8]);
    assert_eq!(accepted("O0"), [0usize; 0]);
    for zero_allowed in ["O*", "O0", "O<6", "O0-2"] {
        assert!(hit(&format!("CH4{zero_allowed}"), "C"), "{zero_allowed}");
    }
    for zero_refused in ["O", "O>0", "O1-2"] {
        assert!(!hit(&format!("CH4{zero_refused}"), "C"), "{zero_refused}");
    }
}

#[test]
fn unnamed_elements_and_hydrogens_are_exact_by_default() {
    assert!(hit("C6H6", "c1ccccc1"));
    assert!(!hit("C6H6", "Oc1ccccc1"));
    assert!(!hit("C6", "c1ccccc1"));
    assert!(hit("C6H*", "c1ccccc1"));
    assert!(!hit("C6H*", "Oc1ccccc1"));
    assert!(hit("C6H*R*", "Oc1ccccc1"));
    assert!(hit("C6H6R*", "Oc1ccccc1"));
    assert!(!hit("C6H5R*", "Oc1ccccc1"));
    // R covers hydrogen when no term names it.
    assert!(hit("C6R*", "c1ccccc1"));
    assert!(hit("C6R6", "c1ccccc1"));
    assert!(hit("CR4", "C"));
    assert!(hit("CH4R0", "C"));
    // An explicit zero excludes an element that R would allow.
    assert!(hit("O0R*", "c1ccccc1"));
    assert!(!hit("O0R*", "Oc1ccccc1"));
}

#[test]
fn classes() {
    for halogen in ["F", "Cl", "Br", "I", "[AtH]"] {
        assert!(hit("HX", halogen), "{halogen}");
        assert!(hit("HQ", halogen), "{halogen}");
        assert!(!hit("HM", halogen), "{halogen}");
    }
    assert!(!hit("H*X", "O"));
    assert!(hit("H*Q", "O"));
    assert!(!hit("Q", "[H]"));
    assert!(!hit("H*Q", "C"));
    for metal in ["[Na+]", "[Fe+2]", "[Al+3]", "[Ge]", "[Sb]", "[Po]", "[U]"] {
        assert!(hit("M", metal), "{metal}");
        assert!(hit("Q", metal), "{metal}");
    }
    for other in ["[B]", "[Si]", "[P]", "[As]", "[Se]", "[Te]", "[He]", "[Xe]"] {
        assert!(!hit("M", other), "{other}");
        assert!(hit("Q", other), "{other}");
    }
    // A class also counts the elements that have their own term.
    assert!(hit("CHCl2X3", "FC(Cl)Cl"));
    assert!(!hit("CHCl2X", "FC(Cl)Cl"));
    // R excludes what a class covers.
    assert!(hit("XR4", "CF")); // C and three H
    assert!(hit("QR8", "CCO")); // two C and six H
}

#[test]
fn wildcard_atoms_are_unnamed_atoms() {
    assert!(!hit("C6H5", "[*]c1ccccc1"));
    assert!(hit("C6H5R", "[*]c1ccccc1"));
    assert!(hit("C6H5Q", "[*]c1ccccc1"));
    assert!(!hit("C6H5M", "[*]c1ccccc1"));
    assert!(!hit("C6H5X", "[*]c1ccccc1"));
}

// ---------------------------------------------------------------------------
// Parser
// ---------------------------------------------------------------------------

#[test]
fn two_letter_symbols() {
    assert!(hit("HCl", "Cl"));
    assert!(hit("NaCl", "[Na+].[Cl-]"));
    assert!(hit("CO", "[C-]#[O+]"));
    assert!(!hit("Co", "[C-]#[O+]"));
    assert!(hit("Co", "[Co]"));
    assert!(hit("Sn", "[Sn]"));
    assert!(!hit("SN", "[Sn]"));
    assert!(hit("Xe", "[Xe]")); // xenon, not a halogen and "e"
    assert!(hit("Mn", "[Mn]")); // manganese, not a metal and "n"
    assert!(hit("Ra", "[Ra]")); // radium, not the rest and "a"
}

#[test]
fn every_element_symbol_parses_to_its_own_element() {
    for z in 1..=118u8 {
        let mut b = MolGraphBuilder::new();
        b.add_atom(z, 0, 0, 0);
        let counts = FormulaCounts::of(&b.finish());
        for other in 1..=118u8 {
            let q = FormulaQuery::parse(props::symbol(other)).unwrap();
            assert_eq!(q.matches(&counts), z == other, "query {other}, atom {z}");
        }
        assert_eq!(
            FormulaQuery::parse("M").unwrap().matches(&counts),
            is_metal(z),
            "metal {z}"
        );
    }
}

#[test]
fn malformed_queries_are_refused_at_the_right_byte() {
    use FormulaError as E;
    let unexpected = |pos, ch| E::UnexpectedChar { pos, ch };
    let unknown = |pos, s: &str| E::UnknownElement {
        pos,
        symbol: s.to_string(),
    };
    let missing = |pos| E::MissingNumber { pos };
    let range = |pos| E::EmptyRange { pos };
    let too_large = |pos| E::ValueOutOfRange {
        pos,
        max: MAX_FORMULA_COUNT,
    };
    let twice = |pos, s: &str| E::DuplicateTerm {
        pos,
        symbol: s.to_string(),
    };
    let huge = format!("C{}", "9".repeat(100_000));
    let cases: &[(&str, FormulaError)] = &[
        ("", E::Empty),
        (" ", unexpected(0, ' ')),
        ("6C", unexpected(0, '6')),
        ("*", unexpected(0, '*')),
        ("<3", unexpected(0, '<')),
        ("c6h6", unexpected(0, 'c')),
        ("C6 H6", unexpected(2, ' ')),
        ("C6H6\n", unexpected(4, '\n')),
        ("C6(H6)", unexpected(2, '(')),
        ("C*2", unexpected(2, '2')),
        ("C2*", unexpected(2, '*')),
        ("C-2", unexpected(1, '-')),
        ("C2-4-6", unexpected(4, '-')),
        ("C>2<6", unexpected(3, '<')),
        ("C<6-7", unexpected(3, '-')),
        ("NH4+", unexpected(3, '+')),
        ("C6.5", unexpected(2, '.')),
        ("Cll", unexpected(2, 'l')),
        ("C6é", unexpected(2, 'é')),
        ("C６", unexpected(1, '６')),
        ("C6\0", unexpected(2, '\0')),
        ("C6D6", unknown(2, "D")),
        ("C2Zz", unknown(2, "Zz")),
        ("C6Hh", unknown(2, "Hh")),
        ("Xx", unknown(0, "Xx")),
        ("AC", unknown(0, "A")),
        ("C2H3O2-", missing(7)),
        ("O<", missing(2)),
        ("O>", missing(2)),
        ("C6O>N", missing(4)),
        ("O<=6", missing(2)),
        ("O>-1", missing(2)),
        ("O2-H", missing(3)),
        ("O6-2", range(1)),
        ("C6O<0", range(3)),
        ("C65536", too_large(1)),
        ("C6H<65536", too_large(4)),
        ("C>65536", too_large(2)),
        ("C0-65536", too_large(3)),
        ("C4294967297", too_large(1)),
        ("C18446744073709551617", too_large(1)),
        (&huge, too_large(1)),
        ("CH3CH3", twice(3, "C")),
        ("X2ClX", twice(4, "X")),
        ("R*R", twice(2, "R")),
    ];
    for (query, want) in cases {
        let got = FormulaQuery::parse(query).expect_err(query);
        assert_eq!(got, *want, "{query:?}");
        assert!(!got.to_string().is_empty());
    }
    assert_eq!(
        FormulaQuery::parse("C2Zz").unwrap_err().to_string(),
        "unknown element symbol \"Zz\" at byte 2"
    );
}

#[test]
fn short_strings_never_panic() {
    // Every string of up to 5 characters over an alphabet that reaches each branch.
    let alphabet = ["C", "l", "X", "R", "0", "9", "-", "<", "*", "é"];
    let mut strings = vec![String::new()];
    let mut parsed = 0;
    for _ in 0..5 {
        strings = strings
            .iter()
            .flat_map(|s| alphabet.iter().map(move |c| format!("{s}{c}")))
            .collect();
        parsed += strings
            .iter()
            .filter(|s| FormulaQuery::parse(s).is_ok())
            .count();
    }
    assert!(parsed > 0);
}

#[test]
fn limits_and_leading_zeros() {
    assert!(FormulaQuery::parse("C65535H0-65535O<65535N>65535").is_ok());
    assert_eq!(FormulaQuery::parse("C06"), FormulaQuery::parse("C6"));
    assert_eq!(
        FormulaQuery::parse(&format!("C{}6", "0".repeat(1_000))),
        FormulaQuery::parse("C6")
    );
}

// ---------------------------------------------------------------------------
// Index
// ---------------------------------------------------------------------------

#[test]
fn empty_index_and_empty_molecule() {
    let empty = FormulaIndex::from_graphs([]);
    assert!(empty.is_empty());
    assert_eq!(empty.len(), 0);
    let any = FormulaQuery::parse("R*").unwrap();
    assert!(empty.search(&any).is_empty());

    // A graph with no atoms is a row like any other.
    let mol = parse_smiles("C").unwrap();
    let none = MolGraphBuilder::new().finish();
    let index = FormulaIndex::from_graphs([&none, &mol, &none]);
    assert_eq!(index.len(), 3);
    assert_eq!(index.search(&any), [0, 1, 2]);
    assert_eq!(index.search(&FormulaQuery::parse("CH4").unwrap()), [1]);
    assert_eq!(index.search(&FormulaQuery::parse("O0").unwrap()), [0, 2]);
}

#[test]
fn large_index_keeps_row_order() {
    // Enough rows for several parallel tasks.
    let f = Fixture::new();
    let copies = 200;
    let rows = f.counts.len();
    let index = FormulaIndex::from_counts((0..copies).flat_map(|_| f.counts.iter().cloned()));
    assert_eq!(index.len(), copies * rows);
    for query in ["C6H6", "C*H*O*", "X>0R*", "M>0R*", "R*"] {
        let one = f.check(query);
        let want: Vec<u32> = (0..copies)
            .flat_map(|c| one.iter().map(move |r| (c * rows) as u32 + r))
            .collect();
        assert_eq!(
            index.search(&FormulaQuery::parse(query).unwrap()),
            want,
            "{query}"
        );
    }
}

#[test]
fn memory_is_proportional_to_distinct_elements() {
    let mols = corpus();
    let entries: usize = mols
        .iter()
        .map(|m| FormulaCounts::of(m).iter().count())
        .sum();
    let bytes = FormulaIndex::from_graphs(&mols).mem_bytes();
    let exact = 5 * entries + size_of::<usize>() * (mols.len() + 1);
    assert!(bytes >= exact, "{bytes} < {exact}");
    // Well under one 119-slot array per row.
    assert!(bytes < 119 * mols.len(), "{bytes}");
}
