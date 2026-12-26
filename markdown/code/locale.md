# Draft


Module	Content
Locale management	Current locale, fallback chain, locale switching, system locale detection
Translation loading	Loading translation files by locale (CSV/RON/FTL, etc.), hot reload
Message formatting	Placeholder substitution, plural rules (can integrate CLDR plural data)
Date/time/number formatting	Locale-aware formatting (can be delegated to ICU4X)
Text direction	LTR/RTL query
Display name interface	Localized names for languages/regions/scripts (data-driven)
Asset path resolution	Localized asset path lookup (such as button.en-US.png)




named placeholders for translation
en: "You have {count} new messages from {sender}"
ja: "{sender}から{count}件の新着メッセージがあります"

Text direction


Language	Categories	Example rule (simplified)
English	one, other	one if n=1, else other
French	one, other	one if n=0 or 1
Russian	one, few, many, other	depends on n mod 10 and n mod 100
Arabic	zero, one, two, few, many, other	six categories
Japanese	other only	no plural distinction
Polish	one, few, many, 
other
complex modulo rules