---
title: Veckomöte plattformsteamet
date: 2026-11-30
start: "09:00"
end: "09:31"
duration: 31 min
languages: [sv]
app: Teams
models: [pianissimo-sv]
---

# Veckomöte plattformsteamet

**Me:** God morgon allihop. Vi kör som vanligt, först en snabb runda och sen har vi tre punkter på agendan: releasen av nya inloggningen, budgeten för molnkostnader och om vi ska byta verktyg för incidenthantering. Sara, vill du börja?

**Others:** Ja, absolut. Förra veckan jobbade jag mest med migreringen av databasen till den nya klustret. Den är klar i staging nu, men vi har inte kört lasttestet än. Jag hoppas få göra det på onsdag. Sen hade jag lite strul med certifikaten på testmiljön, men det löste sig till slut, det var en gammal mellanliggande certifikat som låg kvar.

**Me:** Okej, bra. Behöver du hjälp med lasttestet?

**Others:** Det vore skönt om någon kunde vara med och titta på dashboards medan det körs. Det tar ungefär två timmar.

**Me:** Johan, kan du vara med på onsdag?

**Others:** Ja, det kan jag. Jag har ett möte på förmiddagen men efter lunch är jag fri. Från min sida så har jag mest suttit med larmen. Vi hade väldigt många falsklarm från diskövervakningen, så jag har justerat tröskelvärdena. Det har gått ner från ungefär fyrtio larm per dag till fem. Sen har jag börjat titta på uppgraderingen av Kubernetes till nästa version, men det är inte bråttom.

**Me:** Snyggt med larmen, det har folk klagat på länge. Och Lina?

**Others:** Jag har mest jobbat med den nya inloggningen, och det är väl första punkten egentligen. Ska jag ta det direkt?

**Me:** Ja, kör.

**Others:** Okej. Så status är att allt funkar i staging. Vi har testat med engångskoder via SMS och med appen. Det enda som återstår är att supporten har fått utbildning, och det är bokat till torsdag. Min fråga är om vi släpper på måndag den sjunde december eller om vi väntar till efter jul. Det finns en risk att det blir många supportärenden precis innan helgerna.

**Others:** Jag tycker vi borde vänta. Det är alltid kaos i december.

**Others:** Fast å andra sidan, om vi väntar så tappar vi en månad, och säkerhetsavdelningen har ju sagt att det ska vara ute innan årsskiftet. Det står i revisionsrapporten.

**Me:** Det är ett bra argument. Om revisionen kräver det så har vi inte så mycket val. Jag föreslår att vi släpper måndag den sjunde, men bara för interna användare först, och sen för alla kunder den fjortonde om det inte har dykt upp något. Låter det rimligt?

**Others:** Ja, det låter bra. Då hinner vi se om det är några problem.

**Others:** Jag håller med.

**Me:** Bra, då kör vi på det. Lina, kan du skicka ut ett mejl till supporten och till säkerhetsavdelningen om de datumen?

**Others:** Ja, jag gör det i dag.

**Me:** Toppen. Nästa punkt, molnkostnaderna. Vi ligger ungefär femton procent över budget för november. Johan, du tittade på det?

**Others:** Ja. Det mesta kommer från loggningen. Vi sparar alla loggar i nittio dagar, och debugloggar från testmiljöerna har följt med dit av misstag. Om vi slutar spara debugloggar från testmiljöerna och kortar ner lagringen till trettio dagar för allt utom revisionsloggar så borde vi spara ungefär tolv procent.

**Others:** Trettio dagar är lite kort tycker jag. Ibland behöver vi gå tillbaka längre när vi felsöker.

**Others:** Vi kan ju köra sextio dagar då.

**Me:** Jag tror vi gör så här: debugloggar från test slutar vi spara helt, det är ingen som behöver dem. Och för lagringstiden går vi ner till sextio dagar, revisionsloggarna behåller vi som i dag. Johan, kan du ta fram exakt vad det sparar och ändra det innan nästa veckomöte?

**Others:** Visst, det fixar jag till nästa måndag.

**Me:** Bra. Sen sista punkten, verktyget för incidenthantering. Sara, du har tittat på alternativ.

**Others:** Ja, jag har jämfört tre alternativ. Det vi har i dag är dyrt och ingen gillar det, men att byta är också ett stort jobb, alla runbooks och integrationer måste flyttas. Jag skulle vilja göra en provperiod med ett av alternativen, men jag tycker inte vi ska bestämma något i dag, jag vill att fler ska få testa först.

**Others:** Jag håller med, vi ska inte bestämma något nu. Men jag tycker att du kan boka en demo med leverantören så att alla kan se det.

**Me:** Ja, det låter bra. Vi bestämmer inte om något byte i dag. Sara, boka en demo med leverantören, gärna innan jul om det går, och bjud in hela teamet.

**Others:** Ja, jag tar det.

**Me:** Någon som har något mer? Nej? Då ses vi nästa måndag. Tack allihop.
