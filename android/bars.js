/* Android app only (build.sh adds it to the app's copy of index.html): tells the app the page's background colour
   whenever the theme changes, so the status and navigation bars match. Does nothing in a browser. */
(function(){var a=window.AndroidBars;if(!a)return;
function send(){var m=getComputedStyle(document.body).backgroundColor.match(/[\d.]+/g);if(m)a.set(Math.round(m[0]),Math.round(m[1]),Math.round(m[2]))}
send();new MutationObserver(send).observe(document.documentElement,{attributes:true,attributeFilter:['data-theme']});
matchMedia('(prefers-color-scheme:dark)').addEventListener('change',send)})();
