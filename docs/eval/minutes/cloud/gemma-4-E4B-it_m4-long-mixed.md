# Långt ledningsmöte – 2026-12-04

## Beslut
* Det beslutas att den nya inloggningen släpps för interna användare på måndag den sjunde december, och för alla kunder den fjortonde december om inga problem uppstår.
* Det beslutas att debugloggar från testmiljöer slutar sparas helt.
* Det beslutas att lagringstiden för loggar sänks till sextio dagar för all data utom revisionsloggar.
* Det beslutas att ingen bestämmer sig för ett byte av verktyg för incidenthantering idag, utan en demo bokas och hela teamet bjuds in.
* Det beslutas att offline-läget läggs till i Q1 med en uppskattning på tolv veckor.
* Det beslutas att omdesignen av inställningsskärmen flyttas till Q2.
* Det beslutas att API-dokumentationen för betalningsleverantören skickas senast den femtonde januari.

## Åtgärder
* Lina ska skicka ett mejl till supporten och säkerhetsavdelningen om de datum som beslutats gällande inloggningen. (Lina, idag)
* Johan ska ta fram exakt vad loggförändringarna sparar och ändra det innan nästa veckomöte. (Johan, nästa måndag)
* Sara ska boka en demo med leverantören för incidenthantering, gärna innan jul, och bjuda in hela teamet. (Sara, okänt)
* Priya ska skriva jobbannonsen för Android-utvecklare senast i slutet av nästa vecka. (Priya, slutet av nästa vecka)
* Me ska sorga för att ge tillgång till produktionsloggar till Others. (Me, idag)
* Me ska skicka igen fakturan för extraarbete i november efter att ha fått inköpsordernumret från Others. (Me, okänt)
* Others ska skicka inköpsordernumret till Me. (Others, efter mötet)

## Övrigt
* Det finns en risk att det blir många supportärenden precis innan helgerna vid lansering av inloggningen.
* Enligt revisionsrapporten måste inloggningen vara ute innan årsskiftet.
* Infrastrukturhanteringen definieras nästan helt i Terraform, och ändringar går via pull requests som granskas.
* Det finns en öppen upptäckt från säkerhetsteamet som kräver att access tokens ska förfalla efter femton minuter istället för en timme.
* Ett problem med långsam sökning för stora kunder har identifierats och kan bero på en saknad index.
