package io.github.ankmril.worldtime;

import android.app.Activity;
import android.content.Intent;
import android.content.SharedPreferences;
import android.content.res.Configuration;
import android.graphics.Color;
import android.graphics.Insets;
import android.net.Uri;
import android.os.Build;
import android.os.Bundle;
import android.view.View;
import android.view.Window;
import android.view.WindowInsets;
import android.view.WindowInsetsController;
import android.webkit.JavascriptInterface;
import android.webkit.WebResourceRequest;
import android.webkit.WebResourceResponse;
import android.webkit.WebSettings;
import android.webkit.WebView;
import android.webkit.WebViewClient;
import android.widget.FrameLayout;
import java.io.ByteArrayInputStream;
import java.io.IOException;
import java.util.Collections;

/* The whole app is the web page in a WebView. build.sh packs index.html, css/ and js/ into the APK under
   assets/www, and they're served from https://appassets.androidplatform.net/, a name reserved for this
   that never reaches the network (module scripts won't load from file:// URLs). The app has no internet
   permission. The page draws behind the status and navigation bars, padded clear of them and of the
   keyboard, and bars.js reports the page colour so the bars match it in either theme. */
public class Main extends Activity{
  static final String HOST="appassets.androidplatform.net";
  FrameLayout root;WebView web;SharedPreferences prefs;String key;

  @Override protected void onCreate(Bundle saved){
    super.onCreate(saved);
    prefs=getPreferences(MODE_PRIVATE);
    boolean night=(getResources().getConfiguration().uiMode&Configuration.UI_MODE_NIGHT_MASK)==Configuration.UI_MODE_NIGHT_YES;
    key=night?"bgNight":"bgDay";  // last page colour seen with the system in this mode, so a pinned theme starts in its own colour
    root=new FrameLayout(this);web=new WebView(this);root.addView(web);setContentView(root);

    Window w=getWindow();
    if(Build.VERSION.SDK_INT>=30)w.setDecorFitsSystemWindows(false);
    else w.getDecorView().setSystemUiVisibility(View.SYSTEM_UI_FLAG_LAYOUT_STABLE|View.SYSTEM_UI_FLAG_LAYOUT_FULLSCREEN|View.SYSTEM_UI_FLAG_LAYOUT_HIDE_NAVIGATION);
    w.setStatusBarColor(Color.TRANSPARENT);
    w.setNavigationBarColor(Build.VERSION.SDK_INT<27?0x80000000:Color.TRANSPARENT);  // Android 8.0 can't draw dark navigation buttons
    if(Build.VERSION.SDK_INT>=29)w.setNavigationBarContrastEnforced(false);
    root.setOnApplyWindowInsetsListener((v,in)->{
      if(Build.VERSION.SDK_INT>=30){
        Insets i=in.getInsets(WindowInsets.Type.systemBars()|WindowInsets.Type.displayCutout()|WindowInsets.Type.ime());
        v.setPadding(i.left,i.top,i.right,i.bottom);return WindowInsets.CONSUMED;
      }
      v.setPadding(in.getSystemWindowInsetLeft(),in.getSystemWindowInsetTop(),in.getSystemWindowInsetRight(),in.getSystemWindowInsetBottom());
      return in.consumeSystemWindowInsets();
    });
    bars(prefs.getInt(key,night?0xff0d0e11:0xffe6dcc3));

    WebSettings s=web.getSettings();
    s.setJavaScriptEnabled(true);s.setDomStorageEnabled(true);
    s.setAllowFileAccess(false);s.setAllowContentAccess(false);
    s.setSupportZoom(false);s.setTextZoom(100);  // the chart measures its own text, so system text scaling would make labels overlap
    web.addJavascriptInterface(new Bars(),"AndroidBars");
    web.setWebViewClient(new WebViewClient(){
      @Override public WebResourceResponse shouldInterceptRequest(WebView v,WebResourceRequest req){
        Uri u=req.getUrl();String p=u.getPath();
        if(!HOST.equals(u.getHost())||p==null)return missing();
        if(p.endsWith("/"))p+="index.html";
        try{return new WebResourceResponse(mime(p),null,getAssets().open("www"+p));}
        catch(IOException e){return missing();}
      }
      @Override public boolean shouldOverrideUrlLoading(WebView v,WebResourceRequest req){
        Uri u=req.getUrl();if(HOST.equals(u.getHost()))return false;
        try{startActivity(new Intent(Intent.ACTION_VIEW,u));}catch(Exception e){}  // any outside link opens in the browser
        return true;
      }
    });
    if(saved==null||web.restoreState(saved)==null)web.loadUrl("https://"+HOST+"/index.html");
  }

  static WebResourceResponse missing(){return new WebResourceResponse("text/plain","utf-8",404,"Not Found",Collections.emptyMap(),new ByteArrayInputStream(new byte[0]));}
  static String mime(String p){
    String e=p.substring(p.lastIndexOf('.')+1);
    switch(e){
      case "html":return "text/html";case "css":return "text/css";case "js":return "text/javascript";
      case "woff2":return "font/woff2";case "svg":return "image/svg+xml";case "png":return "image/png";
      case "json":return "application/json";case "wasm":return "application/wasm";default:return "application/octet-stream";
    }
  }

  /* colours the window behind the bars and picks dark or light bar icons to suit it */
  void bars(int c){
    root.setBackgroundColor(c);web.setBackgroundColor(c);
    boolean light=(Color.red(c)*299+Color.green(c)*587+Color.blue(c)*114)/1000>140;
    if(Build.VERSION.SDK_INT>=30){
      int f=WindowInsetsController.APPEARANCE_LIGHT_STATUS_BARS|WindowInsetsController.APPEARANCE_LIGHT_NAVIGATION_BARS;
      getWindow().getInsetsController().setSystemBarsAppearance(light?f:0,f);
    }else{
      View d=getWindow().getDecorView();
      int f=View.SYSTEM_UI_FLAG_LIGHT_STATUS_BAR|(Build.VERSION.SDK_INT>=27?View.SYSTEM_UI_FLAG_LIGHT_NAVIGATION_BAR:0);
      d.setSystemUiVisibility(light?d.getSystemUiVisibility()|f:d.getSystemUiVisibility()&~f);
    }
  }
  public class Bars{
    @JavascriptInterface public void set(int r,int g,int b){
      int c=Color.rgb(r,g,b);
      runOnUiThread(()->{bars(c);prefs.edit().putInt(key,c).apply();});
    }
  }

  @Override protected void onSaveInstanceState(Bundle out){super.onSaveInstanceState(out);web.saveState(out);}
  @Override protected void onResume(){super.onResume();web.onResume();}
  @Override protected void onPause(){web.onPause();super.onPause();}
  @Override protected void onDestroy(){web.destroy();super.onDestroy();}
}
