//! Reference tables: month and weekday names, the place table, the default cities, and zone abbreviations and
//! aliases. Plain data with no logic; add or change places here.

pub const MON:[&str;12]=["Jan","Feb","Mar","Apr","May","Jun","Jul","Aug","Sep","Oct","Nov","Dec"];
pub const WD:[&str;7]=["Sun","Mon","Tue","Wed","Thu","Fri","Sat"];
pub const WDL:[&str;7]=["Sunday","Monday","Tuesday","Wednesday","Thursday","Friday","Saturday"];

/// One place per line: name;zone;lat;lon;aliases. An alias ending in :s is a standard-time abbreviation, :d a
/// daylight one, :a any other abbreviation; plain aliases are names. A line whose zone the browser doesn't know is skipped.
pub const DATA:&str=r#"India;Asia/Kolkata;22;82.5;ist:a,india,indian,bharat,india standard time
Pacific time;America/Los_Angeles;34.05;-118.24;pst:s,pdt:d,pt:a,pacific,pacific standard time:s,pacific daylight time:d
Eastern time;America/New_York;40.71;-74.01;est:s,edt:d,et:a,eastern,eastern standard time:s,eastern daylight time:d
Central time;America/Chicago;41.88;-87.63;cst:s,cdt:d,ct:a,central,central standard time:s,central daylight time:d
Mountain time;America/Denver;39.74;-104.99;mst:s,mdt:d,mt:a,mountain,mountain standard time:s
UTC;UTC;51.48;0;utc:a,z:a,zulu,coordinated universal time
GMT;UTC;51.48;0;gmt:a,greenwich,greenwich mean time
Central Europe;Europe/Paris;48.86;2.35;cet:s,cest:d,central europe,central european,central european time:s,central european summer time:d
Eastern Europe;Europe/Athens;37.98;23.73;eet:s,eest:d,eastern europe,eastern european
Los Angeles;America/Los_Angeles;34.05;-118.24;la,hollywood,california
San Francisco;America/Los_Angeles;37.77;-122.42;sf,bay area,silicon valley,san jose
Seattle;America/Los_Angeles;47.61;-122.33;
Las Vegas;America/Los_Angeles;36.17;-115.14;vegas,nevada
Vancouver;America/Vancouver;49.28;-123.12;british columbia
Phoenix;America/Phoenix;33.45;-112.07;arizona
Denver;America/Denver;39.74;-104.99;colorado
Chicago;America/Chicago;41.88;-87.63;illinois
Dallas;America/Chicago;32.78;-96.8;texas
Houston;America/Chicago;29.76;-95.37;
Austin;America/Chicago;30.27;-97.74;
Mexico City;America/Mexico_City;19.43;-99.13;mexico,cdmx
New York;America/New_York;40.71;-74.01;nyc,ny,new york city,manhattan,brooklyn,new jersey,nj
Boston;America/New_York;42.36;-71.06;massachusetts
Washington DC;America/New_York;38.91;-77.04;washington,dc,washington dc
Atlanta;America/New_York;33.75;-84.39;
Miami;America/New_York;25.76;-80.19;florida
Toronto;America/Toronto;43.65;-79.38;ontario,canada
Montreal;America/Toronto;45.5;-73.57;quebec
Halifax;America/Halifax;44.65;-63.57;ast:s,adt:d,atlantic,nova scotia
St. John's;America/St_Johns;47.56;-52.71;nst:s,ndt:d,newfoundland
Anchorage;America/Anchorage;61.22;-149.9;akst:s,akdt:d,alaska
Honolulu;Pacific/Honolulu;21.31;-157.86;hst:a,hawaii
São Paulo;America/Sao_Paulo;-23.55;-46.63;brt:a,sao paulo,brazil
Rio de Janeiro;America/Sao_Paulo;-22.91;-43.17;rio
Buenos Aires;America/Argentina/Buenos_Aires;-34.6;-58.38;art:a,argentina
Santiago;America/Santiago;-33.45;-70.67;clt:a,chile
Lima;America/Lima;-12.05;-77.04;peru
Bogotá;America/Bogota;4.71;-74.07;bogota,colombia
Caracas;America/Caracas;10.48;-66.9;venezuela
London;Europe/London;51.51;-0.13;bst:d,uk,britain,great britain,united kingdom,england,british,british summer time:d
Manchester;Europe/London;53.48;-2.24;
Edinburgh;Europe/London;55.95;-3.19;scotland
Dublin;Europe/Dublin;53.35;-6.26;ireland,irish
Reykjavik;Atlantic/Reykjavik;64.15;-21.94;iceland
Lisbon;Europe/Lisbon;38.72;-9.14;wet:s,portugal,western european
Madrid;Europe/Madrid;40.42;-3.7;spain
Barcelona;Europe/Madrid;41.39;2.17;
Paris;Europe/Paris;48.86;2.35;france
Marseille;Europe/Paris;43.3;5.37;marseilles
Monaco;Europe/Monaco;43.74;7.42;monte carlo
Brussels;Europe/Brussels;50.85;4.35;belgium
Amsterdam;Europe/Amsterdam;52.37;4.9;netherlands,holland
Berlin;Europe/Berlin;52.52;13.4;germany
Frankfurt;Europe/Berlin;50.11;8.68;
Munich;Europe/Berlin;48.14;11.58;
Zurich;Europe/Zurich;47.38;8.54;switzerland
Geneva;Europe/Zurich;46.2;6.14;
Milan;Europe/Rome;45.46;9.19;
Rome;Europe/Rome;41.9;12.5;italy
Vienna;Europe/Vienna;48.21;16.37;austria
Prague;Europe/Prague;50.08;14.44;czechia,czech republic
Warsaw;Europe/Warsaw;52.23;21.01;poland
Copenhagen;Europe/Copenhagen;55.68;12.57;denmark
Stockholm;Europe/Stockholm;59.33;18.07;sweden
Oslo;Europe/Oslo;59.91;10.75;norway
Helsinki;Europe/Helsinki;60.17;24.94;finland
Budapest;Europe/Budapest;47.5;19.04;hungary
Belgrade;Europe/Belgrade;44.79;20.45;serbia
Athens;Europe/Athens;37.98;23.73;greece
Bucharest;Europe/Bucharest;44.43;26.1;romania
Kyiv;Europe/Kiev;50.45;30.52;kiev,ukraine
Istanbul;Europe/Istanbul;41.01;28.98;trt:a,turkey,turkiye
Moscow;Europe/Moscow;55.76;37.62;msk:a,russia
Cairo;Africa/Cairo;30.04;31.24;egypt
Casablanca;Africa/Casablanca;33.57;-7.59;morocco
Lagos;Africa/Lagos;6.52;3.38;wat:a,nigeria
Accra;Africa/Accra;5.6;-0.19;ghana
Nairobi;Africa/Nairobi;-1.29;36.82;eat:a,kenya
Addis Ababa;Africa/Addis_Ababa;9.03;38.74;ethiopia
Johannesburg;Africa/Johannesburg;-26.2;28.05;sast:a,south africa,joburg
Cape Town;Africa/Johannesburg;-33.92;18.42;
Tel Aviv;Asia/Jerusalem;32.09;34.78;israel,jerusalem
Riyadh;Asia/Riyadh;24.71;46.68;saudi arabia,saudi,ksa
Doha;Asia/Qatar;25.29;51.53;qatar
Dubai;Asia/Dubai;25.2;55.27;gst:a,uae,united arab emirates,gulf
Abu Dhabi;Asia/Dubai;24.45;54.38;
Tehran;Asia/Tehran;35.69;51.39;iran
Karachi;Asia/Karachi;24.86;67.01;pkt:a,pakistan
Lahore;Asia/Karachi;31.55;74.34;
Mumbai;Asia/Kolkata;19.08;72.88;bombay
New Delhi;Asia/Kolkata;28.61;77.21;delhi
Bengaluru;Asia/Kolkata;12.97;77.59;bangalore
Hyderabad;Asia/Kolkata;17.39;78.49;
Chennai;Asia/Kolkata;13.08;80.27;madras
Kolkata;Asia/Kolkata;22.57;88.36;calcutta
Pune;Asia/Kolkata;18.52;73.86;
Colombo;Asia/Colombo;6.93;79.86;sri lanka
Kathmandu;Asia/Kathmandu;27.72;85.32;npt:a,nepal
Dhaka;Asia/Dhaka;23.81;90.41;bangladesh
Bangkok;Asia/Bangkok;13.76;100.5;ict:a,thailand
Ho Chi Minh City;Asia/Ho_Chi_Minh;10.82;106.63;ho chi minh,saigon,hcmc,vietnam
Hanoi;Asia/Ho_Chi_Minh;21.03;105.85;
Jakarta;Asia/Jakarta;-6.21;106.85;wib:a,indonesia
Singapore;Asia/Singapore;1.35;103.82;sgt:a
Kuala Lumpur;Asia/Kuala_Lumpur;3.14;101.69;myt:a,kl,malaysia
Manila;Asia/Manila;14.6;120.98;pht:a,philippines
Hong Kong;Asia/Hong_Kong;22.32;114.17;hkt:a,hk
Shanghai;Asia/Shanghai;31.23;121.47;china,china standard time
Beijing;Asia/Shanghai;39.9;116.41;peking
Shenzhen;Asia/Shanghai;22.54;114.06;
Taipei;Asia/Taipei;25.03;121.57;taiwan
Seoul;Asia/Seoul;37.57;126.98;kst:a,korea,south korea
Tokyo;Asia/Tokyo;35.68;139.69;jst:a,japan,japan standard time
Osaka;Asia/Tokyo;34.69;135.5;
Perth;Australia/Perth;-31.95;115.86;awst:a
Adelaide;Australia/Adelaide;-34.93;138.6;acst:s,acdt:d
Brisbane;Australia/Brisbane;-27.47;153.03;queensland
Sydney;Australia/Sydney;-33.87;151.21;aest:s,aedt:d,aet:a,australia
Melbourne;Australia/Melbourne;-37.81;144.96;
Auckland;Pacific/Auckland;-36.85;174.76;nzst:s,nzdt:d,nzt:a,new zealand,nz
Wellington;Pacific/Auckland;-41.29;174.78;"#;

/// The cities on the graph until the list is edited.
pub const DEFAULTS:[&str;6]=["Los Angeles","New York","London","Dubai","Tokyo","Sydney"];

/// Abbreviations shown for a zone: standard time first, then daylight time if it has one.
pub const ABBR:&[(&str,&str)]=&[
  ("Africa/Addis_Ababa","EAT"),("Africa/Cairo","EET EEST"),("Africa/Johannesburg","SAST"),
  ("Africa/Lagos","WAT"),("Africa/Nairobi","EAT"),("America/Anchorage","AKST AKDT"),
  ("America/Argentina/Buenos_Aires","ART"),("America/Chicago","CST CDT"),("America/Denver","MST MDT"),
  ("America/Halifax","AST ADT"),("America/Los_Angeles","PST PDT"),("America/Mexico_City","CST"),
  ("America/New_York","EST EDT"),("America/Phoenix","MST"),("America/Sao_Paulo","BRT"),
  ("America/St_Johns","NST NDT"),("America/Toronto","EST EDT"),("America/Vancouver","PST PDT"),
  ("Asia/Bangkok","ICT"),("Asia/Dubai","GST"),("Asia/Ho_Chi_Minh","ICT"),
  ("Asia/Hong_Kong","HKT"),("Asia/Jakarta","WIB"),("Asia/Jerusalem","IST IDT"),
  ("Asia/Karachi","PKT"),("Asia/Kathmandu","NPT"),("Asia/Kolkata","IST"),
  ("Asia/Kuala_Lumpur","MYT"),("Asia/Manila","PHT"),("Asia/Seoul","KST"),
  ("Asia/Shanghai","CST"),("Asia/Singapore","SGT"),("Asia/Tokyo","JST"),
  ("Atlantic/Reykjavik","GMT"),("Australia/Adelaide","ACST ACDT"),("Australia/Brisbane","AEST"),
  ("Australia/Melbourne","AEST AEDT"),("Australia/Perth","AWST"),("Australia/Sydney","AEST AEDT"),
  ("Europe/Amsterdam","CET CEST"),("Europe/Athens","EET EEST"),("Europe/Belgrade","CET CEST"),
  ("Europe/Berlin","CET CEST"),("Europe/Brussels","CET CEST"),("Europe/Bucharest","EET EEST"),
  ("Europe/Budapest","CET CEST"),("Europe/Copenhagen","CET CEST"),("Europe/Dublin","GMT IST"),
  ("Europe/Helsinki","EET EEST"),("Europe/Istanbul","TRT"),("Europe/Kiev","EET EEST"),
  ("Europe/Lisbon","WET WEST"),("Europe/London","GMT BST"),("Europe/Madrid","CET CEST"),
  ("Europe/Monaco","CET CEST"),("Europe/Moscow","MSK"),("Europe/Oslo","CET CEST"),
  ("Europe/Paris","CET CEST"),("Europe/Prague","CET CEST"),("Europe/Rome","CET CEST"),
  ("Europe/Stockholm","CET CEST"),("Europe/Vienna","CET CEST"),("Europe/Warsaw","CET CEST"),
  ("Europe/Zurich","CET CEST"),("Pacific/Auckland","NZST NZDT"),("Pacific/Honolulu","HST"),
];

/// Legacy and alias zone ids, mapped to the ids used in DATA and ABBR.
pub const CANON:&[(&str,&str)]=&[
  ("Asia/Calcutta","Asia/Kolkata"),("Asia/Katmandu","Asia/Kathmandu"),
  ("Asia/Saigon","Asia/Ho_Chi_Minh"),("Europe/Kyiv","Europe/Kiev"),
  ("America/Buenos_Aires","America/Argentina/Buenos_Aires"),("America/Montreal","America/Toronto"),
  ("US/Pacific","America/Los_Angeles"),("US/Mountain","America/Denver"),
  ("US/Central","America/Chicago"),("US/Eastern","America/New_York"),
  ("Etc/UTC","UTC"),("Etc/GMT","UTC"),
  ("GMT","UTC"),("Etc/Universal","UTC"),
  ("Universal","UTC"),("Zulu","UTC"),
  ("Etc/Zulu","UTC"),
];

/// City names from the browser's zone ids that are not added to the name index.
pub const SKIP:&[&str]=&["wake","easter","midway","truk","chuuk","yap","johnston","enderbury","kanton","jersey","guernsey","stanley","knox","marengo","vevay","winamac","center","salem","beulah","tell city","petersburg","monticello","vincennes","rankin inlet","resolute","creston","regina","nome"];
