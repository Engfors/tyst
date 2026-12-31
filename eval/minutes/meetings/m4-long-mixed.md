---
title: Långt ledningsmöte
date: 2026-12-04
start: "09:00"
end: "10:55"
duration: 1 h 55 min
languages: [sv, en]
app: Teams
models: [pianissimo-sv, parakeet-tdt-0.6b-v3]
---

# Långt ledningsmöte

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

**Me:** So, tell me about the app you're building.

**Others:** It's called Tyst, which means quiet in Swedish. It's a small desktop app that transcribes meetings and lets you dictate text into any program. The main idea is that everything runs on your own computer. Nothing is sent to the cloud.

**Me:** Why does that matter so much to you?

**Others:** A lot of the meetings I'm in are with customers, and they talk about things that really shouldn't end up on someone else's server. Most transcription tools today upload the audio somewhere, and you just have to trust that it's handled properly. I'd rather not have to trust anyone.

**Me:** Isn't it slower to run it locally?

**Others:** It used to be. But the models have become a lot smaller and faster over the last couple of years. On a modern laptop you can transcribe faster than real time without even using the graphics card. That's what we're testing right now, actually. We're comparing a few models to see which one handles Swedish and English best.

**Me:** What's the hardest part?

**Others:** Meetings where people switch languages. In Sweden that happens all the time. Someone starts in Swedish, then a colleague from another office joins and everyone switches to English. Getting the app to follow along without mixing everything up is the tricky bit.

**Me:** Could you walk me through the project you finished this spring?

**Others:** Sure. We moved a customer's whole platform from their own data center to a public cloud. They had around sixty services, some of them more than ten years old, and very little documentation.

**Me:** Where did you start?

**Others:** We started by talking to the people who actually ran the systems every day. The documentation said one thing, but the people knew what really happened at three in the morning when something broke. That gave us a much more honest picture.

**Me:** Did anything go badly?

**Others:** Of course. One of the older systems had a license tied to the physical hardware, and nobody had noticed. We found out two weeks before the planned move, and it took a month of negotiation to sort out. So the timeline slipped.

**Me:** What would you do differently next time?

**Others:** I would spend more time on the boring questions early on. Licenses, contracts, who owns which system. The technical work is usually the easy part. It's everything around it that takes time.

**Me:** And the customer, are they happy?

**Others:** I think so. Their costs are a bit lower, but more importantly, they can make changes in days instead of months. That was the real goal.

**Me:** I heard you ran the Stockholm Marathon this year. How did it go?

**Others:** It went better than I expected, honestly. I finished in just under four hours, which was my goal. The first half felt easy, maybe too easy. Around kilometer thirty my legs started to complain, and the last part along the water was really tough.

**Me:** How long did you train for it?

**Others:** About five months. I followed a plan I found online, four runs a week. One long run on Sundays, a couple of shorter ones, and one session with intervals, which I hated every single time.

**Me:** What kept you motivated?

**Others:** I joined a running club near where I live. Having people waiting for you at seven in the morning, even when it's raining, makes it very hard to stay in bed. And they gave great advice about shoes and food and things like that.

**Me:** Would you do it again?

**Others:** Right after the race I said never again. Two days later I was already looking at races for next year. I think I'd like to try a trail race next time, something in the mountains, with fewer people and more nature.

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

**Me:** How do you manage infrastructure in your team today?

**Others:** Almost everything is defined in Terraform. We keep the code in GitHub, and every change goes through a pull request that someone else has to review. When the pull request is merged, a pipeline runs the plan and applies it, first to staging and then to production.

**Me:** What about secrets?

**Others:** Those live in HashiCorp Vault. Applications get short-lived credentials from Vault when they start, so we don't have passwords lying around in config files. It took a while to set up, but it's one of the best decisions we've made.

**Me:** And the applications themselves?

**Others:** They run as containers on Kubernetes. We package each service with Helm, so a deploy is basically a new chart version going through the same pipeline. If something looks wrong in staging, we simply don't promote it.

**Me:** What's the biggest headache?

**Others:** State drift. Someone changes a setting by hand in the cloud console during an incident, and then Terraform no longer matches reality. We run a nightly job that detects state drift and posts it in our team channel, so at least we find out quickly.

**Me:** Okay, quick check-in. How was your week?

**Others:** Busy, but good. I finished the login fix and sent it for review on Wednesday.

**Me:** Nice. Did anyone look at it yet?

**Others:** Karin had a look this morning. She had two small comments, nothing big.

**Me:** Great. What's next?

**Others:** The search page. It's really slow for large customers. I think there's a missing index, but I want to measure first.

**Me:** Makes sense. Do you need anything from me?

**Others:** Maybe access to the production logs. I only have access to staging right now.

**Me:** I'll sort that out today.

**Others:** Thanks. Oh, and I'll be off on Friday. My daughter has a school play.

**Me:** No problem. Just put it in the calendar.

**Others:** Will do.

**Me:** Anything else on your mind?

**Others:** Not really. Well, actually, the build is getting slow. It takes almost twenty minutes now.

**Me:** Yeah, I've noticed. Let's bring it up at the team meeting.

**Others:** Sounds good.

**Me:** Välkommen hit! Du började ju hos oss i måndags. Hur har första veckan varit?

**Others:** Thanks, it's been great so far. A lot of new names and faces, but everyone has been really welcoming. I'm still trying to find my way around the office, though.

**Me:** Ja, det är lite av en labyrint. Har du hunnit träffa hela teamet?

**Others:** Most of them, I think. I had lunch with a few people on Tuesday, and yesterday we had the planning meeting, so I got to see how you work together.

**Me:** Vad tyckte du om mötet? Var det mycket svenska?

**Others:** Some of it was in Swedish, yes. I understood maybe half. But people switched to English whenever I asked something, which was very kind.

**Me:** Vi försöker hålla mötena på engelska när du är med, men vi glömmer ibland.

**Others:** That's completely fine. It's actually good practice for me. I'm taking Swedish lessons on Thursday evenings, so I want to hear as much as possible.

**Me:** Vad roligt! Säg till om du vill att vi pratar svenska med dig på fikat.

**Others:** Yes, please. Slowly, though.

**Me:** Innan de andra ansluter, hur ser läget ut med leveransen?

**Others:** Det ser bra ut. Vi är klara med det mesta, det som återstår är testerna av betalflödet. De blev försenade eftersom testmiljön låg nere i två dagar förra veckan.

**Me:** Hinner ni klart till fredag?

**Others:** Jag tror det, om inget nytt dyker upp. Men jag vill inte lova något förrän vi har kört hela testsviten en gång.

**Me:** Okej, då säger vi det till kunden. Nu ser jag att de har anslutit, så vi byter till engelska.

**Others:** Hi everyone, thanks for joining. We were just going through the status of the delivery.

**Me:** Yes, so the short version is that we're almost done. The only part left is testing the payment flow. Our test environment was down for two days last week, so that slipped a little.

**Others:** Are we still on track for Friday?

**Me:** We think so. We'll run the full test suite tomorrow, and I'll send an update by the end of the day. If anything fails, you'll hear from us right away.

**Others:** Great. Then let's talk again on Thursday. Thanks, everyone.

**Me:** Hej Anders, innan resten av ert team ansluter, hur ser det ut från er sida med integrationen?

**Others:** Hej. Ja, den fungerar i vår testmiljö nu, men vi har sett att svarstiderna ibland går upp mot tre sekunder när vi hämtar kontoutdrag. Det måste vi titta på innan vi går live, för kravet är under en sekund.

**Me:** Okej, det har jag inte hört förut. Vet ni om det gäller alla anrop eller bara de stora utdragen?

**Others:** Mest de stora, när det är mer än tolv månader bakåt. Men jag ser att Emma och Tom har anslutit nu, så vi kanske ska byta till engelska.

**Me:** Yes, let's switch to English. Hi Emma, hi Tom, welcome. Anders just mentioned that the response times for large statements go up to around three seconds.

**Others:** Hi. Yes, that's the main thing we wanted to talk about today. Our requirement is one second at the ninety fifth percentile. Can you fix that before go-live?

**Me:** I think so. The most likely reason is that we fetch the whole history and then filter. We could add pagination so you get twelve months at a time. Would that work for you?

**Others:** Pagination is fine for us, as long as the default page is the last twelve months. Tom, does that work with the app?

**Others:** It works, but we need the new API documentation at least two weeks before go-live, so our developers can update the client.

**Me:** That's fair. When is go-live now? I had the fifteenth of January in my notes.

**Others:** We actually moved it. The board wanted to wait until after the quarterly report, so the new date is the second of February.

**Me:** Okay, the second of February, good to know. Then we have more time. So we add pagination with a default of twelve months, and we send you the updated API documentation by the fifteenth of January at the latest. Does that sound good?

**Others:** Yes, agreed.

**Me:** Good. Who on your side should get the documentation?

**Others:** Send it to me, Emma, and I'll forward it to the developers.

**Me:** Ska vi äta lunch?

**Others:** Sure. Where?

**Me:** Thairestaurangen på hörnet?

**Others:** We went there yesterday.

**Me:** Just det. Sushi då?

**Others:** Too expensive.

**Me:** Pizzerian?

**Others:** Fine by me.

**Me:** Tolv?

**Others:** Twelve thirty. I have a call.

**Me:** Okej, halv ett. Förresten, fick du mitt mejl?

**Others:** About the offer? Yes, I read it this morning.

**Me:** Och?

**Others:** It looks good. I just have one question about the price.

**Me:** Vi tar det över lunchen. Ska vi fråga Anna?

**Others:** She's working from home today.

**Me:** Synd. Och Erik?

**Others:** He's in Gothenburg all week.

**Me:** Då blir det bara vi två.

**Others:** That's fine. See you by the elevator.

**Me:** Vi ses.

**Me:** Vi tar en snabb genomgång av incidenten i tisdags. Kan du börja med att berätta vad som hände?

**Others:** Sure. At around ten past two, customers started reporting that they couldn't log in. Our monitoring picked it up a few minutes later. It turned out that a certificate on the login service had expired during the night.

**Me:** Hur kunde det hända? Vi har ju larm för certifikat som håller på att gå ut.

**Others:** We do, but this one was created manually a year ago, outside our normal process. So it was never added to the monitoring. Nobody knew it existed.

**Me:** Hur lång tid tog det att lösa? Och hur många kunder märkte av det, tror du?

**Others:** About forty minutes from the first report. Most of that time went to finding the problem. Once we knew it was the certificate, replacing it took less than five minutes.

**Me:** Vad gör vi för att det inte ska hända igen? Jag vill inte behöva förklara samma sak för ledningen en gång till.

**Others:** Two things. First, we're going through every service to find certificates that aren't in the monitoring. Second, we're moving all certificates to automatic renewal, so nobody has to remember them at all.

**Me:** Bra. Kan du skriva ihop det och skicka till ledningsgruppen innan fredag? Ta gärna med tidslinjen också, så att de ser hur snabbt vi faktiskt agerade.

**Others:** Yes, I'll have it done by Thursday.

**Me:** Welcome to the show. Today I'm talking to someone who has spent the last ten years building software for Swedish hospitals. Thanks for coming.

**Others:** Thanks for having me. Happy to be here.

**Me:** For our English-speaking listeners, we'll do the rest of this conversation in Swedish, but there will be a summary in the show notes.

**Others:** Så, berätta. Hur hamnade du inom vården?

**Me:** Helt av en slump, faktiskt. Jag sökte ett jobb som utvecklare på ett litet bolag i Linköping, och först efter intervjun förstod jag att alla deras kunder var regioner och sjukhus. Jag tänkte att jag stannar ett år. Det blev tio.

**Others:** Vad är det som är speciellt med att bygga system för vården?

**Me:** Att felen får verkliga konsekvenser. Om ett system för webbhandel går ner förlorar någon pengar. Om ett journalsystem går ner kan en läkare inte se vilken medicin en patient tål. Det gör att man tänker på ett annat sätt kring tester och kring hur man inför förändringar.

**Others:** Och vad önskar du att fler visste om det arbetet?

**Me:** Att personalen är otroligt duktig på att hitta egna lösningar när systemen inte räcker till. Vi har mycket att lära av hur de faktiskt jobbar.

**Others:** That's a great place to stop. Thanks again for joining us.

**Me:** Perfect. Next thing on my list was the security review. Where are we with that?

**Others:** Our security team has one open finding. They want the access tokens to expire after fifteen minutes instead of one hour.

**Others:** Do we really need fifteen minutes? It will mean a lot more token refreshes.

**Others:** That's what the policy says. I don't think we can negotiate it.

**Me:** We can do fifteen minutes, it's a configuration change on our side. I'll make that change in the test environment this week, so your security team can verify it.

**Others:** Great, thank you. I'll tell them to test it next week.

**Me:** And the last thing, the invoice for the extra work in November. Did that reach you?

**Others:** I haven't seen it. Can you send it again? And please put the purchase order number on it, otherwise our finance department sends it back.

**Me:** Yes, of course. Could you send me the purchase order number? I don't think I have it.

**Others:** I'll send it to you right after the meeting.

**Me:** Thanks. Then I'll resend the invoice once I have it. Anything else from your side?

**Others:** No, I think that's all. Thanks everyone.

**Me:** Thank you, talk soon. Anders, stanna kvar en minut om du har tid.

**Others:** Ja, visst.

**Me:** Jag ville bara säga att vi kanske behöver lite mer tid för pagineringen än jag sa. Om det blir problem så hör jag av mig senast på fredag nästa vecka.

**Others:** Det är lugnt. Hör av dig bara.

**Me:** Du var ju i fjällen förra veckan, hur var det?

**Others:** Det var fantastiskt, faktiskt. Vi gick från Abisko till Nikkaluokta, alltså den norra delen av Kungsleden. Det tog sex dagar, och vi hade tur med vädret nästan hela tiden. Bara en dag regnade det ordentligt, och då satt vi mest i stugan och spelade kort.

**Me:** Sov ni i stugor hela vägen?

**Others:** Nej, vi blandade. Ett par nätter tältade vi, och resten sov vi i fjällstugorna. Stugorna är bekväma, men de blir ganska fulla i augusti, så man får räkna med att dela rum med folk man inte känner.

**Me:** Vad var det bästa med turen?

**Others:** Jag tror det var dagen när vi gick över Tjäktjapasset. Det blåste så mycket att vi knappt kunde stå upp, men när vi kom över krönet öppnade sig hela dalen framför oss. Det är svårt att beskriva. Man blir väldigt liten.

**Me:** Och det sämsta?

**Others:** Myggen, utan tvekan. Och att ryggsäcken vägde nästan arton kilo första dagen. Nästa gång packar jag mindre, det lovar jag.

**Me:** Skulle du rekommendera turen till någon som aldrig har vandrat i fjällen?

**Others:** Ja, absolut. Den norra delen är välmarkerad och det finns stugor med jämna mellanrum, så man är aldrig särskilt långt från hjälp. Men köp bra kängor och gå in dem innan. Det är mitt viktigaste råd.

**Me:** Hur går det med köket?

**Others:** Det går framåt, men långsammare än vi trodde. Vi rev ut de gamla skåpen i början av september, och sedan visade det sig att golvet under diskbänken var fuktskadat. Så då fick vi riva upp det också och låta det torka i nästan tre veckor.

**Me:** Oj. Hade ni räknat med det?

**Others:** Nej, inte alls. Hantverkaren sa att det är vanligt i hus från sjuttiotalet, att det har läckt lite i många år utan att någon har märkt det. Det var väl tur att vi upptäckte det nu i stället för om tio år.

**Me:** Hur har ni gjort med maten under tiden?

**Others:** Vi har en liten kokplatta och en mikro i tvättstugan. Det fungerar, men man tröttnar ganska snabbt på pasta och soppa. Barnen tycker att det är roligt, de kallar det för campingveckan.

**Me:** När tror ni att det är klart?

**Others:** Om allt går enligt planen ska bänkskivan monteras nästa fredag, och sedan kommer elektrikern veckan efter. Så förhoppningsvis kan vi laga riktig mat igen till jul. Men jag har slutat lova saker högt.

**Me:** Kan du berätta hur en vanlig arbetsdag ser ut för dig?

**Others:** Det beror lite på dagen, men oftast börjar jag runt halv åtta hemma. Då går jag igenom mejlen och planerar vad som måste bli klart innan lunch. Klockan nio har vi ett kort avstämningsmöte i teamet där alla säger vad de jobbar med och om något står still.

**Me:** Jobbar du mest hemifrån?

**Others:** Ungefär hälften av tiden. Tisdagar och torsdagar är jag på kontoret, för då är de flesta andra där också. Det är de dagarna jag lägger möten där man behöver rita på en tavla eller diskutera något svårt. Hemma försöker jag skydda förmiddagarna så att jag kan jobba ostört.

**Me:** Vad är svårast med att jobba på distans?

**Others:** Att veta när man ska sluta. På kontoret finns det en naturlig gräns, man tar sin jacka och går hem. Hemma är datorn alltid inom räckhåll. Jag har börjat stänga av aviseringarna klockan fem, och det har faktiskt hjälpt mer än jag trodde.

**Me:** Och det bästa?

**Others:** Att slippa pendla. Det sparar mig nästan två timmar om dagen, och den tiden lägger jag hellre på att träna eller på att hämta barnen tidigt.

**Me:** Ni ska ju åka iväg på konferens med hela avdelningen i januari. Hur långt har ni kommit med planeringen?

**Others:** Vi har bokat lokalen, det är en gård utanför Uppsala som tar emot ungefär fyrtio personer. Två dagar, med en övernattning. Det var det viktigaste att få klart tidigt, för de bra ställena blir fullbokade redan på hösten.

**Me:** Vad är tanken med dagarna?

**Others:** Första dagen handlar om året som har gått och vad vi vill uppnå nästa år. Ledningen presenterar målen på förmiddagen, och sedan delar vi upp oss i mindre grupper som får diskutera vad målen betyder för just deras arbete. Andra dagen är friare. Där vill vi att folk ska lära känna varandra över gränserna mellan grupperna.

**Me:** Hur har ni gjort med budgeten?

**Others:** Den är stramare än förra året, så vi har fått prioritera. Vi har strukit middagen med underhållning och lägger pengarna på bra mat och en riktigt duktig samtalsledare i stället. Jag tror att folk uppskattar det mer i längden.

**Me:** Finns det något du oroar dig för?

**Others:** Vädret, ärligt talat. Om det blir snöstorm som för två år sedan kommer hälften inte fram. Så vi har en reservplan där man kan delta via länk, även om det inte blir samma sak.

**Me:** Okay, let's get started. The goal today is to agree on the three big things for the first quarter. I sent out the list of candidates on Friday. Priya, do you want to start with the offline mode?

**Others:** Sure. So offline mode has been the number one request in the app store reviews for six months. The estimate is about eight weeks for two developers. The hard part is syncing changes when you come back online, especially if the same item was edited on two devices.

**Others:** Eight weeks sounds optimistic to me. Last time we did sync work it took twice as long as planned.

**Others:** That's fair. Maybe we should say ten to twelve weeks to be safe.

**Me:** Let's use twelve weeks then. Even so, I think it should be on the list, it's what the users keep asking for. Any objections?

**Others:** No, I agree.

**Others:** Agreed.

**Me:** Good, offline mode is in, with twelve weeks. Next is the redesign of the settings screen. Marco?

**Others:** Yeah. The settings screen is a mess, but honestly it's not blocking anyone. Design says they need at least four weeks before we can start building. I'd rather push it to the second quarter.

**Me:** Does anyone feel strongly that it should be in Q1?

**Others:** Not really. Support gets a few questions about it, but not many.

**Me:** Okay, then the settings redesign moves to Q2. Marco, can you tell the design team so they can plan for it?

**Others:** Will do, I'll talk to them tomorrow.

**Me:** Hej, har du en minut?

**Others:** Ja, absolut. Vad gäller det?

**Me:** Vi behöver hitta en tid för genomgången med ekonomi.

**Others:** Okej. När passar det dem?

**Me:** De föreslog onsdag eftermiddag.

**Others:** Onsdag går inte för mig, då är jag hos tandläkaren.

**Me:** Torsdag morgon då?

**Others:** Hur tidigt?

**Me:** Klockan nio.

**Others:** Nio fungerar. Hur länge håller det på?

**Me:** En timme, kanske lite mer.

**Others:** Kan vi säga en timme och boka en till om det behövs? Jag har ett annat möte klockan tio.

**Me:** Visst. Ska vi ses här eller köra digitalt?

**Others:** Digitalt är enklast, Lisa sitter ju i Malmö den veckan.

**Me:** Stämmer. Jag skickar en inbjudan.

**Others:** Toppen. Lägg gärna in underlaget i inbjudan så att jag hinner läsa på.

**Me:** Det gör jag. Något mer?

**Others:** Nej, det var allt. Tack!

**Me:** Tack själv. Hörs!

**Me:** Hur jobbar ni med infrastrukturen i dag?

**Others:** Allt ligger i Terraform. Varje miljö har sin egen katalog, och koden ligger i GitHub. När någon vill ändra något skapar man en pull request, och sedan måste minst en kollega godkänna den innan den får mergas.

**Me:** Och vad händer sedan?

**Others:** Då startar en pipeline som kör en plan mot staging. Om planen ser rimlig ut körs apply automatiskt, och sedan väntar pipelinen på ett manuellt godkännande innan samma ändring går ut i produktion.

**Me:** Har ni problem med state drift?

**Others:** Ja, tyvärr. Det händer att någon ändrar en inställning direkt i konsolen när det brinner, och sedan glömmer att uppdatera Terraform. Då får vi state drift, och nästa plan vill plötsligt ta bort något som alla trodde skulle finnas kvar.

**Me:** Hur hanterar ni det?

**Others:** Vi har ett nattligt jobb i vår pipeline som kör en plan mot alla miljöer och larmar om den hittar state drift. Det är inte perfekt, men vi upptäcker det åtminstone inom ett dygn i stället för när någon försöker deploya nästa gång.

**Me:** Ni har ju infört Vault det senaste året. Varför?

**Others:** Förut låg lösenord och nycklar lite överallt. En del i konfigurationsfiler, en del som variabler i vår pipeline, och en del, ärligt talat, i någons anteckningar. Vi ville ha ett ställe för alla hemligheter, och HashiCorp Vault var det självklara valet eftersom vi redan kör Terraform.

**Me:** Hur fungerar det i praktiken?

**Others:** När en container startar loggar den in i Vault med sitt servicekonto i Kubernetes och får tillbaka kortlivade inloggningsuppgifter till databasen. De gäller i en timme och förnyas automatiskt. Så ingen människa behöver någonsin se lösenordet.

**Me:** Var det svårt att införa?

**Others:** Tekniskt sett inte särskilt. Det svåra var att få alla team att sluta lägga hemligheter i GitHub. Vi lade till en kontroll i varje pull request som stoppar bygget om den hittar något som ser ut som en nyckel. Det var inte populärt de första veckorna.

**Me:** Och nu?

**Others:** Nu tänker ingen på det längre. Det är så det ska vara. Vault är en av de där sakerna man bara märker när den inte fungerar.

**Me:** Thanks. Third candidate was the payment provider migration. The contract with the old provider ends on the thirtieth of April, so this one isn't really optional.

**Others:** Right. And it's mostly backend work, but we need to update the checkout screens and run the certification tests with the new provider. I'd estimate four weeks for the app side.

**Others:** Who's doing the certification? Last time it was a nightmare to get test cards.

**Others:** I can own that. I did the certification at my last job, so I know the process.

**Me:** Great, thanks Aisha. So payment migration is the third item, Aisha owns the certification. That gives us offline mode, payment migration, and then we have room for one smaller thing. There was a suggestion to add dark mode.

**Others:** Dark mode is small, maybe two weeks. But we said the same thing about the widget and that took six.

**Others:** I'd skip dark mode. We're already at capacity with offline mode at twelve weeks.

**Me:** Yeah, I think you're right. Let's not commit to dark mode this quarter. If we have time at the end, we can pick it up, but it's not on the plan.

**Others:** Makes sense.

**Me:** Okay. One more thing, hiring. We got approval for one more developer, but realistically they won't start before March. Priya, can you write the job ad by the end of next week?

**Others:** Yes, I can do that. Should it be iOS or Android?

**Me:** Android. We're short there. And I'll put the plan into the roadmap document and share it with the product managers by Friday. Is there anything else?

**Others:** Just a reminder that the office is closed between Christmas and New Year.

**Me:** Good point. Thanks everyone, that was productive.

**Me:** Hur ser en vanlig deploy ut hos er?

**Others:** Varje tjänst byggs som en container och paketeras med Helm. När en utvecklare mergar till huvudgrenen bygger vår pipeline en ny image, taggar den med versionsnumret och uppdaterar chartet i Helm.

**Me:** Och sedan går den direkt ut?

**Others:** Nej, först går den till staging. Där kör vi ett antal automatiska tester mot klustret i staging. Om testerna går igenom kan man flytta versionen till produktion med en knapptryckning.

**Me:** Vad händer om något går fel i produktion?

**Others:** Då gör vi en rollback med Helm. Det tar ungefär en minut, och Kubernetes ser till att de nya containrarna inte tar emot trafik förrän de gamla har ersatts, så användarna märker oftast ingenting.

**Me:** Vad har varit svårast med Kubernetes?

**Others:** Att få utvecklarna att förstå varför deras container startar om hela tiden. Oftast handlar det om att man har satt för lite minne. Vi har skrivit en kort guide om det, och sedan dess har frågorna i vår kanal blivit betydligt färre.

**Me:** Skulle du välja Kubernetes igen?

**Others:** För oss, ja. Men för ett litet team med två tjänster hade jag nog valt något enklare. Det är lätt att underskatta hur mycket jobb det är att drifta ett kluster.

**Me:** Hur ser er kodgranskning ut?

**Others:** Allt går via pull requests i GitHub. Vi har en regel att en pull request inte får vara större än att man hinner granska den på en kvart. Blir den större ska den delas upp.

**Me:** Varför just en kvart?

**Others:** För att stora pull requests inte granskas på riktigt. Folk scrollar igenom, skriver ser bra ut och godkänner. Små ändringar får betydligt bättre feedback, och de går dessutom snabbare att deploya.

**Me:** Använder ni några verktyg för att automatisera granskningen?

**Others:** Ja, vi har en pipeline som körs på varje pull request. Den kör tester, kontrollerar formateringen och kör en plan om ändringen rör Terraform. Resultatet läggs upp som en kommentar direkt i GitHub, så att granskaren ser exakt vad som kommer att hända i staging.

**Me:** Hur länge får en pull request ligga och vänta?

**Others:** Målet är att någon ska ha tittat på den inom fyra timmar. Vi följer upp det varje vecka, och om det börjar dra iväg tar vi upp det på retrospektivet.

**Me:** Du hade jour i helgen. Hände det något?

**Others:** Ja, på lördagskvällen gick ett larm om att betaltjänsten svarade långsamt. Jag loggade in och såg att flera containrar hade startats om i Kubernetes de senaste tio minuterna.

**Me:** Vad var orsaken?

**Others:** Det visade sig att en deploy från fredagen hade fått fel minnesgräns. I staging hade det fungerat, men där är ju trafiken mycket lägre. Så jag gjorde en rollback med Helm, och efter ett par minuter var allt stabilt igen.

**Me:** Hur kunde fel värde komma med?

**Others:** Någon hade ändrat värdet direkt i klustret under en tidigare incident och sedan aldrig fört in det i koden i GitHub. När vår pipeline deployade den nya versionen skrevs den manuella ändringen över. Det är egentligen samma sorts state drift som vi har med Terraform, fast i Kubernetes.

**Me:** Fick du hjälp av någon?

**Others:** Jag behövde inloggningsuppgifter till databasen för att kontrollera att inga betalningar hade fastnat, och dem hämtade jag från Vault. Annars klarade jag det själv. Men på måndagen skapade jag en pull request som lägger in rätt minnesgräns i koden, så att det inte händer igen.
