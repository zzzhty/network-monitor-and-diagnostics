// Built with npm run build in web/. Edit src/ instead.
/*!
Copyright (c) 2016-2026 [Svelte Contributors](https://github.com/sveltejs/svelte/graphs/contributors)

Permission is hereby granted, free of charge, to any person obtaining a copy of this software and associated documentation files (the "Software"), to deal in the Software without restriction, including without limitation the rights to use, copy, modify, merge, publish, distribute, sublicense, and/or sell copies of the Software, and to permit persons to whom the Software is furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY, FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM, OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE SOFTWARE.

Copyright 2022 Benjamin McCann

Permission is hereby granted, free of charge, to any person obtaining a copy of this software and associated documentation files (the “Software”), to deal in the Software without restriction, including without limitation the rights to use, copy, modify, merge, publish, distribute, sublicense, and/or sell copies of the Software, and to permit persons to whom the Software is furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED “AS IS”, WITHOUT WARRANTY OF ANY KIND, EXPRESS OR IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY, FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM, OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE SOFTWARE.

MIT License

Copyright (c) Luke Edwards <luke.edwards05@gmail.com> (lukeed.com)

Permission is hereby granted, free of charge, to any person obtaining a copy of this software and associated documentation files (the "Software"), to deal in the Software without restriction, including without limitation the rights to use, copy, modify, merge, publish, distribute, sublicense, and/or sell copies of the Software, and to permit persons to whom the Software is furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY, FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM, OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE SOFTWARE.

*/
(() => {
"use strict";var NmdRead=(()=>{var Go=Object.defineProperty;var Nl=Object.getOwnPropertyDescriptor;var Rl=Object.getOwnPropertyNames;var Cl=Object.prototype.hasOwnProperty;var ca=e=>{throw TypeError(e)};var Ol=(e,t,r)=>t in e?Go(e,t,{enumerable:!0,configurable:!0,writable:!0,value:r}):e[t]=r;var Dl=(e,t)=>{for(var r in t)Go(e,r,{get:t[r],enumerable:!0})},Ml=(e,t,r,n)=>{if(t&&typeof t=="object"||typeof t=="function")for(let o of Rl(t))!Cl.call(e,o)&&o!==r&&Go(e,o,{get:()=>t[o],enumerable:!(n=Nl(t,o))||n.enumerable});return e};var Il=e=>Ml(Go({},"__esModule",{value:!0}),e);var P=(e,t,r)=>Ol(e,typeof t!="symbol"?t+"":t,r),Gi=(e,t,r)=>t.has(e)||ca("Cannot "+r);var l=(e,t,r)=>(Gi(e,t,"read from private field"),r?r.call(e):t.get(e)),B=(e,t,r)=>t.has(e)?ca("Cannot add the same private member more than once"):t instanceof WeakSet?t.add(e):t.set(e,r),Y=(e,t,r,n)=>(Gi(e,t,"write to private field"),n?n.call(e,r):t.set(e,r),r),T=(e,t,r)=>(Gi(e,t,"access private method"),r);var i_={};Dl(i_,{capabilities:()=>ml,date:()=>tt,finite:()=>_e,installTheme:()=>yl,mountViews:()=>o_,overview:()=>bl,postJSON:()=>gl,snapshot:()=>hl});var g=!1;var cr=Array.isArray,_a=Array.prototype.indexOf,_r=Array.prototype.includes,bn=Array.from,ji=Object.keys,xe=Object.defineProperty,Ge=Object.getOwnPropertyDescriptor,Wi=Object.getOwnPropertyDescriptors,Ki=Object.prototype,da=Array.prototype,tn=Object.getPrototypeOf,Xi=Object.isExtensible;var je=()=>{};function jo(e){for(var t=0;t<e.length;t++)e[t]()}function Wo(){var e,t,r=new Promise((n,o)=>{e=n,t=o});return{promise:r,resolve:e,reject:t}}function Zi(e,t){if(Array.isArray(e))return e;if(t===void 0)return Array.from(e);if(!(Symbol.iterator in Object(e))){let n=Math.min(t,e.length);return Array.from({length:n},(o,i)=>e[i])}let r=[];for(let n of e)if(r.push(n),r.length===t)break;return r}var vt=Symbol("$state"),Ko=Symbol("component"),oo=Symbol("legacy props"),Xo=Symbol("proxy path"),Zo=Symbol("attributes"),io=Symbol("class"),Ji=Symbol("style"),so=Symbol("text");var Qi=Symbol("hmr anchor"),En=new class extends Error{constructor(){super(...arguments);P(this,"name","StaleReactionError");P(this,"message","The reaction that called `getAbortSignal()` was re-run or destroyed")}},Jo=!!globalThis.document?.contentType&&globalThis.document.contentType.includes("xml"),ao=1,Dr=3,rt=8,Qo=11,pa={fragment:Qo,element:ao,text:Dr,comment:rt};var yt={};var oe=Symbol("uninitialized"),Rt=Symbol("filename");var fo="http://www.w3.org/1999/xhtml",$n="http://www.w3.org/2000/svg",ei="http://www.w3.org/1998/Math/MathML";var dr="font-weight: bold",pr="font-weight: normal";function va(e){g?console.warn("%c[svelte] await_reactivity_loss\n%cDetected reactivity loss when reading `".concat(e,"`. This happens when state is read in an async function after an earlier `await`\nhttps://svelte.dev/e/await_reactivity_loss"),dr,pr):console.warn("https://svelte.dev/e/await_reactivity_loss")}function ma(e,t){g?console.warn("%c[svelte] await_waterfall\n%cAn async derived, `".concat(e,"` (").concat(t,") was not read immediately after it resolved. This often indicates an unnecessary waterfall, which can slow down your app\nhttps://svelte.dev/e/await_waterfall"),dr,pr):console.warn("https://svelte.dev/e/await_waterfall")}function ha(){g?console.warn("%c[svelte] derived_inert\n%cReading a derived belonging to a now-destroyed effect may result in stale values\nhttps://svelte.dev/e/derived_inert",dr,pr):console.warn("https://svelte.dev/e/derived_inert")}function ga(){g?console.warn("%c[svelte] flush_sync_ignored\n%cIn Svelte 6, `flushSync` will be a no-op while updates are being processed. Its callback will still run, but pending updates will not be flushed by this call. Using the `experimental.async` flag opts into this behaviour today\nhttps://svelte.dev/e/flush_sync_ignored",dr,pr):console.warn("https://svelte.dev/e/flush_sync_ignored")}function wa(e,t,r){g?console.warn("%c[svelte] hydration_attribute_changed\n%cThe `".concat(e,"` attribute on `").concat(t,"` changed its value between server and client renders. The client value, `").concat(r,"`, will be ignored in favour of the server value\nhttps://svelte.dev/e/hydration_attribute_changed"),dr,pr):console.warn("https://svelte.dev/e/hydration_attribute_changed")}function rn(e){g?console.warn("%c[svelte] hydration_mismatch\n%c".concat(e?"Hydration failed because the initial UI does not match what was rendered on the server. The error occurred near ".concat(e):"Hydration failed because the initial UI does not match what was rendered on the server","\nhttps://svelte.dev/e/hydration_mismatch"),dr,pr):console.warn("https://svelte.dev/e/hydration_mismatch")}function xa(){g?console.warn("%c[svelte] lifecycle_double_unmount\n%cTried to unmount a component that was not mounted\nhttps://svelte.dev/e/lifecycle_double_unmount",dr,pr):console.warn("https://svelte.dev/e/lifecycle_double_unmount")}function ti(e){g?console.warn("%c[svelte] state_proxy_equality_mismatch\n%cReactive `$state(...)` proxies and the values they proxy have different identities. Because of this, comparisons with `".concat(e,"` will produce unexpected results\nhttps://svelte.dev/e/state_proxy_equality_mismatch"),dr,pr):console.warn("https://svelte.dev/e/state_proxy_equality_mismatch")}function ya(){g?console.warn("%c[svelte] svelte_boundary_reset_noop\n%cA `<svelte:boundary>` `reset` function only resets the boundary the first time it is called\nhttps://svelte.dev/e/svelte_boundary_reset_noop",dr,pr):console.warn("https://svelte.dev/e/svelte_boundary_reset_noop")}var A=!1;function le(e){A=e}var O;function Z(e){if(e===null)throw rn(),yt;return O=e}function We(){return Z($e(O))}function H(e){if(A){if($e(O)!==null)throw rn(),yt;O=e}}function kn(e=1){if(A){for(var t=e,r=O;t--;)r=$e(r);O=r}}function er(e=!0){for(var t=0,r=O;;){if(ye(r)===rt){var n=nt(r)??"";if(n==="]"){if(t===0)return r;t-=1}else(n==="["||n==="[!"||n.startsWith("[?")||n[0]==="["&&!isNaN(Number(n.slice(1))))&&(t+=1)}var o=$e(r);e&&vr(r),r=o}}function nn(e){if(!e||ye(e)!==rt)throw rn(),yt;return nt(e)??""}function ni(e){return e===this.v}function oi(e,t){return e!=e?t==t:e!==t||e!==null&&typeof e=="object"||typeof e=="function"}function ii(e){return!oi(e,this.v)}function ba(e){if(g){let t=new Error("invariant_violation\nAn invariant violation occurred, meaning Svelte's internal assumptions were flawed. This is a bug in Svelte, not your app \u2014 please open an issue at https://github.com/sveltejs/svelte, citing the following message: \"".concat(e,'"\nhttps://svelte.dev/e/invariant_violation'));throw t.name="Svelte error",t}else throw new Error("https://svelte.dev/e/invariant_violation")}function $a(e){if(g){let t=new Error("custom_renderer_unsupported_operation\n`".concat(e,"` is not supported when rendering with a custom renderer\nhttps://svelte.dev/e/custom_renderer_unsupported_operation"));throw t.name="Svelte error",t}else throw new Error("https://svelte.dev/e/custom_renderer_unsupported_operation")}function Ta(){if(g){let e=new Error("derived_references_self\nA derived value cannot reference itself recursively\nhttps://svelte.dev/e/derived_references_self");throw e.name="Svelte error",e}else throw new Error("https://svelte.dev/e/derived_references_self")}function es(e,t,r){if(g){let n=new Error("each_key_duplicate\n".concat(r?"Keyed each block has duplicate key `".concat(r,"` at indexes ").concat(e," and ").concat(t):"Keyed each block has duplicate key at indexes ".concat(e," and ").concat(t),"\nhttps://svelte.dev/e/each_key_duplicate"));throw n.name="Svelte error",n}else throw new Error("https://svelte.dev/e/each_key_duplicate")}function Sa(e,t,r){if(g){let n=new Error("each_key_volatile\nKeyed each block has key that is not idempotent \u2014 the key for item at index ".concat(e," was `").concat(t,"` but is now `").concat(r,"`. Keys must be the same each time for a given item\nhttps://svelte.dev/e/each_key_volatile"));throw n.name="Svelte error",n}else throw new Error("https://svelte.dev/e/each_key_volatile")}function ka(){if(g){let e=new Error("effect_update_depth_exceeded\nMaximum update depth exceeded. This typically indicates that an effect reads and writes the same piece of state\nhttps://svelte.dev/e/effect_update_depth_exceeded");throw e.name="Svelte error",e}else throw new Error("https://svelte.dev/e/effect_update_depth_exceeded")}function Aa(){if(g){let e=new Error("hydration_failed\nFailed to hydrate the application\nhttps://svelte.dev/e/hydration_failed");throw e.name="Svelte error",e}else throw new Error("https://svelte.dev/e/hydration_failed")}function ts(){if(g){let e=new Error("invalid_bundler_config\nSvelte's DOM operations have not been initialized. This can happen if a bundler incorrectly removes side-effect-only imports. Check the `sideEffects` setting in your package.json\nhttps://svelte.dev/e/invalid_bundler_config");throw e.name="Svelte error",e}else throw new Error("https://svelte.dev/e/invalid_bundler_config")}function Na(e){if(g){let t=new Error("props_invalid_value\nCannot do `bind:".concat(e,"={undefined}` when `").concat(e,"` has a fallback value\nhttps://svelte.dev/e/props_invalid_value"));throw t.name="Svelte error",t}else throw new Error("https://svelte.dev/e/props_invalid_value")}function Ra(e){if(g){let t=new Error("rune_outside_svelte\nThe `".concat(e,"` rune is only available inside `.svelte` and `.svelte.js/ts` files\nhttps://svelte.dev/e/rune_outside_svelte"));throw t.name="Svelte error",t}else throw new Error("https://svelte.dev/e/rune_outside_svelte")}function Ca(){if(g){let e=new Error("state_descriptors_fixed\nProperty descriptors defined on `$state` objects must contain `value` and always be `enumerable`, `configurable` and `writable`.\nhttps://svelte.dev/e/state_descriptors_fixed");throw e.name="Svelte error",e}else throw new Error("https://svelte.dev/e/state_descriptors_fixed")}function Oa(){if(g){let e=new Error("state_prototype_fixed\nCannot set prototype of `$state` object\nhttps://svelte.dev/e/state_prototype_fixed");throw e.name="Svelte error",e}else throw new Error("https://svelte.dev/e/state_prototype_fixed")}function Da(){if(g){let e=new Error("state_unsafe_mutation\nUpdating state inside `$derived(...)`, `$inspect(...)` or a template expression is forbidden. If the value should not be reactive, declare it without `$state`\nhttps://svelte.dev/e/state_unsafe_mutation");throw e.name="Svelte error",e}else throw new Error("https://svelte.dev/e/state_unsafe_mutation")}function Ma(){if(g){let e=new Error("svelte_boundary_reset_onerror\nA `<svelte:boundary>` `reset` function cannot be called while an error is still being handled\nhttps://svelte.dev/e/svelte_boundary_reset_onerror");throw e.name="Svelte error",e}else throw new Error("https://svelte.dev/e/svelte_boundary_reset_onerror")}var D=!1,Mr=!1,Ft=!1,G=!1;var on=[];function La(){var e=on;on=[],jo(e)}function Ye(e){if(on.length===0&&!sn){var t=on;queueMicrotask(()=>{t===on&&La()})}on.push(e)}function Fa(){for(;on.length>0;)La()}var Fl=-7169;function ue(e,t){e.f=e.f&Fl|t}function Ir(e){(e.f&512)!==0||e.edges===null?ue(e,1024):ue(e,4096)}function Pt(e){let t=new Error,r=Pl();return r.length===0?null:(r.unshift("\n"),xe(t,"stack",{value:r.join("\n")}),xe(t,"name",{value:e}),t)}function Pl(){let e=Error.stackTraceLimit;Error.stackTraceLimit=1/0;let t=new Error().stack;if(Error.stackTraceLimit=e,!t)return[];let r=t.split("\n"),n=[];for(let o=0;o<r.length;o++){let i=r[o],s=i.replaceAll("\\","/");if(i.trim()!=="Error"){if(i.includes("validate_each_keys"))return[];s.includes("svelte/src/internal")||s.includes("node_modules/.vite")||n.push(i)}}return n}function uo(e,t){if(!g)throw new Error("invariant(...) was not guarded by if (DEV)");e||ba(t)}var W=null;function mr(e){W=e}var Bt=null;function An(e){Bt=e}var Yt=null;function si(e){Yt=e}function bt(e,t=!1,r){W={p:W,i:!1,c:null,e:null,s:e,x:null,r:N,l:Mr&&!t?{s:null,u:null,$:[]}:null},g&&(W.function=r,Yt=r)}function Et(e){var t=W,r=t.e;if(r!==null){t.e=null;for(var n of r)Ba(n)}return e!==void 0&&(t.x=e),t.i=!0,W=t.p,g&&(Yt=W?.function??null),ai(e)}function ai(e={}){return xe(e,Ko,{value:!0}),e}function Vt(){return!Mr||W!==null&&W.l===null}var b=null;function rs(e){b=e}var li=0,fi=[];function De(e){var t=b;return b=e,li+=1,A&&e!==null&&(le(!1),fi.push(li)),t}function Me(e){fi[fi.length-1]===li&&(fi.pop(),le(!0)),li-=1,b=e}function ui(e,t,r,n){var o=N,i=t.map(Vt()?Lr:an);if(g&&i.forEach((c,d)=>{c.label=t[d].toString().replace("() => ","").replaceAll("$.eager(() => ","$state.eager(").replace(/\$\.get\((.+?)\)/g,(p,w)=>w)}),!D){n(i);return}var s=e.filter(c=>!c.settled);if(s.length>0){var a=Ya(),f=ns(),u=s.length===1?s[0].promise:Promise.all(s.map(c=>c.promise));u.then(()=>{if((o.f&16384)===0){a(s[0].run.get_batch());try{h()}catch(c){ot(c,o)}co()}}).finally(f)}else h();function h(){if(!e.some(p=>p.failed)){if(r.length===0){n(i);return}var c=r.map(p=>Va(p)),d=null;st(()=>{for(var p of c)if(Ha(p)){v(p);return}d!==null?R.revalidate_branch(d):d=me(()=>{try{n([...i,...c])}catch(w){ot(w,o)}})},65536)}}}function Ya(){var e=N,t=C,r=W,n=R,o=G?b:null;if(g)var i=Bt;return function(a=n){Ce(e),ke(t),mr(r),G&&rs(o),a!==null&&(e.f&16384)===0&&Ke(a).activate(),g&&(os(null),An(i))}}var Bl=!1;function co(e=!0){Bl=!1,Ce(null),ke(null),mr(null),G&&rs(null),e&&R?.deactivate(),g&&(os(null),An(null))}var ci=null;function ns(){var e=N,t=e.b,r=Ke(R);return r.increment(e),t?.update_effect_pending(1),()=>{t?.update_effect_pending(-1),Ke(r).decrement(e)}}function Ke(e){for(;e.merged!==null;)e=e.merged;return e}function qa(e){return"{".concat(e.toString().replace(/^async \(\) => /,"").replace(/^\(/,"").replace(/\$\.get\((.+?)\)/g,(t,r)=>r).replace(/\$\.track_reactivity_loss\((.+?)\)\(\)/g,(t,r)=>r).replace(/\)$/,""),"}")}var mt=null;function os(e){mt=e}var po=new Set;function Lr(e){var t=2050;N!==null&&(N.f|=524288);let r={ctx:W,deps:null,dv:null,edges:null,effects:null,equals:ni,f:t,fn:e,reactions:null,rv:0,v:oe,wv:0,parent:N,ac:null};return g&&Ft&&(r.created=Pt("created at")),r}var Ht=Symbol("obsolete");function Va(e,t,r,n){var o=ht(oe);o.f|=4194304,g&&(o.label=t??qa(e));var i=new Set,s=ci,a=s&&R,f=s&&[];function u(h=!1){var c=f;if(c!==null){f=h?null:[],h&&(a=null);for(let d of c)d()}}return is(()=>{var h=N;g&&(mt={effect:h,effect_deps:new Set,warned:!1});var c=Wo();try{var d=e();if(d===oe)return;var p=Promise.resolve(d),w=_t?.signal;p.then(E=>{co(),w?.aborted||c.resolve(E)},E=>{co(),!(w?.aborted||E===En&&s===null)&&c.reject(E===En?Ht:E)})}catch(E){c.reject(E)}if(g){if(mt){if(h.deps!==null)for(let E=0;E<ct;E+=1)mt.effect_deps.add(h.deps[E]);if(fe!==null)for(let E=0;E<fe.length;E+=1)mt.effect_deps.add(fe[E])}mt=null}var m=R,_=ns();m.async_deriveds.get(h)?.reject(Ht),i.add(c),m.async_deriveds.set(h,c);let y=(E,S=void 0)=>{if(g&&(uo(ie===null,"Batch is currently active"),mt=null),f!==null&&S!==Ht&&(a??(a=m),Ke(m)!==Ke(a))){f.push(()=>{var $=(h.f&16384)!==0||(m.linked?m.async_deriveds.get(h)!==c:!Ke(m).linked);y(E,$?Ht:S)});return}if(_(),i.delete(c),S){if(f!==null&&a!==null&&(i.size>0||S===Ht)&&Ke(a)===Ke(m)&&Ke(m).async_deriveds.get(h)===c){a=null,u();return}else if(S===Ht)return}var x=o.equals(E)&&!S&&(o.f&8388608)===0;Ke(m).capture(o,S??E,x,!!S),s!==null&&(s.switch(m),s.continued.push(()=>u(!0)),s=null),n?.(S),n=void 0,g&&r!==void 0&&!o.equals(E)&&(po.add(o),setTimeout(()=>{po.has(o)&&(h.f&16384)===0&&(ma(o.label,r),po.delete(o))}))};c.promise.then(y,E=>y(null,E||"unknown"))}),Le(()=>{n?.(Ht),n=void 0;for(let h of i)h.reject(Ht);f!==null&&queueMicrotask(()=>u(!0))}),o}function Ha(e){return(F?.get(e)??e).v===oe}function ge(e){let t=Lr(e);return D||di(t),t}function an(e){let t=Lr(e);return t.equals=ii,t}function Yl(e){var t=e.effects;if(t!==null){e.effects=null;for(var r=0;r<t.length;r+=1)we(t[r])}}var ss=[];function Cn(e){var t=N,r=e.parent;if(!ut&&r!==null&&e.v!==oe&&(r.f&24576)!==0)return ha(),Ir(e),e.v;g&&_r.call(ss,e)&&Ta(),Ce(r);var n=hr;g&&(as(new Set),ss.push(e));try{return Yl(e),ls(e)}finally{Ce(t),g&&(as(n),ss.pop())}}function On(e){var t=e;if(Fr(t)){var r=ie?.records,n=r?.get(t);n!==void 0&&vo(n.deps,n.dv)?(r.delete(t),vi(t,n)):Cn(t)}}function Dn(e){var t=lt,r=t.get(e);if(r!==void 0||at!==null&&(e.f&512)===0&&(r=za(e),r!==void 0))return r;var n=Mn,o=ie,i=F.get(e),s=i??e,a=i===void 0?(e.f&67108864)!==0:i.assigned,f=o.get_record(e);return a&&!pi((f??e).deps,s.wv)?r=s:f!==void 0&&vo(f.deps,f.dv)?r=f:i===void 0&&!a&&e.dv!==null&&vo(e.deps,e.dv)?r=e:(Cn(e),r=o.records?.get(e)??e),(e.f&512)!==0?t.set(e,r):at!==null&&Ga(e,r,n),r}function Ua(e){if(e.effects!==null)for(let t of e.effects)(t.teardown||(t.f&134217728)!==0)&&(t.teardown?.(),ho(t),t.fn!==null&&(t.teardown=je),go(t),mo(t))}function fs(e){if(e.effects!==null)for(let t of e.effects)t.teardown&&t.fn!==null&&or(t)}var Fe=null,fn=null,R=null,mi=null,ce=null;function Ti(e){ce=e}function bo(e){var t=ce={reverted_values:new Map(ce?.reverted_values),derived_cache:new Map,parent:ce};for(let[r,n]of e??[])t.reverted_values.set(r,n);return t}function bs(e){for(var t=ce;t!==null;t=t.parent)t.reverted_values.delete(e),t.derived_cache.clear()}var F=null,lt=null,ie=null,cs=null,hi=new Set,Br=new Set,sn=!1,_n=null,xo=null,ja=0,yo=new Set,ln=null,us=0,Hl=1,gi=null,Wa=0,_s=[],bi=[];function Za(e){for(let t=bi.length-1;t>=0;t--)e.wv>=bi[t]&&_s[t].push(e)}var Eo,$o,Ze,Ut,Ln,zt,Je,wr,Pr,To,cn,k,ds,In,Ja,ps,Qa,vs,ef,tf,ms,hs,xi,qt,rf,gs,yi,ws,nf,wo,Ei=class Ei{constructor(){B(this,k);P(this,"id",Hl++);P(this,"started",!1);P(this,"linked",!0);P(this,"prev",null);P(this,"next",null);P(this,"async_deriveds",new Map);P(this,"current",new Map);P(this,"previous",new Map);P(this,"records",null);P(this,"folded",[]);B(this,Eo,null);B(this,$o,null);B(this,Ze,new Map);B(this,Ut,[]);B(this,Ln,null);B(this,zt,new Map);B(this,Je,[]);B(this,wr,new Set);B(this,Pr,new Set);P(this,"is_fork",!1);P(this,"merged",null);P(this,"merge_requests",new Set);B(this,To,!1);B(this,cn,!1);fn===null?Fe=fn=this:(fn.next=this,this.prev=fn),fn=this}is_skipped(t){for(var r=t;r!==null;r=r.parent)if(T(this,k,In).call(this,r))return!0;return!1}is_blocked_by(t,r=null){if(!D)return!1;for(var n=t;n!==null&&n!==r;n=n.parent)if(T(this,k,In).call(this,n)||(n.f&16512)===128&&n.b.is_pending)return!1;return n===r}is_boundary_ready(t){if(!D)return!0;for(var r=t;r!==null;r=r.parent)if((r.f&24576)!==0||T(this,k,In).call(this,r))return!1;for(var n=Fe;n!==null;n=n.next)if(!(n!==this&&!l(n,To))){for(let o of l(n,Ze).keys())if(this.is_blocked_by(o,t))return!1}return!0}skip_effect(t){l(this,wr).add(t),l(this,Pr).delete(t)}unskip_effect(t){(l(this,wr).delete(t)||!l(this,Pr).has(t)&&((t.f&33554432)!==0||this.folded.some(r=>l(r,wr).has(t))))&&this.revalidate_branch(t),l(this,Pr).add(t)}get has_skipped_branches(){return l(this,wr).size>0}unskip_new_effect(t){l(this,Pr).add(t)}revalidate_branch(t){for(var r=t.first;r!==null;r=r.next){var n=r.f;(n&24576)===0&&!T(this,k,In).call(this,r)&&((n&131168)===0&&r.fn!==null&&this.schedule(r,4096),this.revalidate_branch(r))}}capture(t,r,n,o=!1,i=null){var s=this.previous.get(t),a=Gl(this,t);s===void 0&&(s=a?.previous.get(t),s===void 0&&(t.v!==oe||(t.f&4194306)===0)&&(s={v:t.v,wv:t.wv,e:(t.f&8388608)!==0,assigned:(t.f&67108864)!==0}),s!==void 0&&this.previous.set(t,s)),ut?bs(t):s!==void 0&&(ce?.reverted_values.set(t,s),ce?.derived_cache.clear());var f={v:r,wv:n?t.wv:Ao(),e:o,assigned:(t.f&2)!==0,async:(t.f&4194304)!==0};this.current.set(t,f),wi&&(un??(un=new Set)).add(t),F?.set(t,f),n&&ko(),lt?.delete(t),!this.is_fork&&a!==null&&a.previous.set(t,f),!this.is_fork&&!n&&a===null&&jl(t,f),n||(ln=null,us=0,this.mark(t,2048,i),ln=null,ys&&hr.size>0&&Si===0&&Es())}deactivate(){R=mi=F=lt=ie=null}flush(){var r;var t=bo(this.previous);try{if(T(this,k,ps).call(this),hi.size>0)for(let n of hi)hi.delete(n),n.linked&&!l(n,cn)&&T(r=n,k,ps).call(r)}finally{if(ja=0,cs=null,_n=null,xo=null,ce=t.parent,this.deactivate(),g){for(let n of yo)n.updated=null;yo.clear()}}}discard(){T(this,k,gs).call(this,l(this,$o));for(let t of this.async_deriveds.values())t.reject(Ht);T(this,k,wo).call(this),l(this,Ln)?.resolve()}commit_writes(){D&&(Y(this,To,!0),T(this,k,rf).call(this),this.linked&&this.prev!==null&&T(this,k,nf).call(this))}increment(t){if(D){var r=l(this,Ze).get(t)??0;l(this,Ze).set(t,r+1)}}decrement(t){D&&(l(this,Ut).push(t),!l(this,cn)&&(Y(this,cn,!0),Ye(()=>{Y(this,cn,!1),this.linked&&this.flush()})))}oncommit(t){(l(this,Eo)??Y(this,Eo,new Map)).set(t,yr?.size?yr:null)}ondiscard(t){(l(this,$o)??Y(this,$o,new Map)).set(t,yr?.size?yr:null)}settled(){return(l(this,Ln)??Y(this,Ln,Wo())).promise}static ensure(){if(R===null){let t=R=new Ei;mi===null&&!sn&&Ye(()=>{t.started||t.flush()})}return R}activate(){var t;if(R=this,ie=this,gi!==this.id&&(gi=null),!D){F=lt=null;return}if(this.folded=[],!this.is_fork&&this.prev===null&&this.next===null){F=lt=null;return}F=new Map(this.current),lt=new Map;for(let r=Fe;r!==null;r=r.next)if(!(r===this||r.is_fork))if(r.id<this.id&&T(t=r,k,ms).call(t,this))this.folded.push(r);else for(let[n,o]of r.previous)!F.has(n)&&((n.f&2)!==0||!n.equals(o.v))&&F.set(n,o)}get_record(t){for(var r=this.records?.get(t),n=this.folded.length;r===void 0&&n--;)r=this.folded[n].records?.get(t);return r}mark(t,r,n=null){var o=t.reactions;if(o!==null){var i=Vt(),s=o.length;if(us+=s,us>1e5&&ln===null&&(ln=new Set),ln!==null){if(ln.has(t))return;ln.add(t)}for(var a=0;a<s;a++){var f=o[a],u=f.f;if(!(!i&&f===N)){var h=(u&2048)===0;if(ys&&(u&131072)!==0)this.is_fork||(h&&ue(f,r),hr.add(f));else if((u&2)!==0){h&&ue(f,r);var c=f;lt?.delete(c),this.mark(c,4096,n)}else if(h){var d=f;(u&16)!==0&&gr!==null&&(ue(d,r),gr.add(d)),n!==null?(ue(d,r),n.push(d)):this.schedule(d,r)}}}}}schedule(t,r){if(cs=t,mi===this||!this.started&&!this.is_fork&&t===C){T(this,k,yi).call(this,t,r);return}if(!this.started&&!this.is_fork&&this.prev===null&&this.next===null&&ie===null){T(this,k,yi).call(this,t,r);return}(t.f&2097152)===0&&(r=4096),T(this,k,xi).call(this,t,r)}};Eo=new WeakMap,$o=new WeakMap,Ze=new WeakMap,Ut=new WeakMap,Ln=new WeakMap,zt=new WeakMap,Je=new WeakMap,wr=new WeakMap,Pr=new WeakMap,To=new WeakMap,cn=new WeakMap,k=new WeakSet,ds=function(){if(!D)return!1;if(this.is_fork)return!0;for(let t of l(this,Ze).keys())if(this.is_blocked_by(t))return!0;return!1},In=function(t){return l(this,wr).has(t)||(t.f&33554432)!==0&&!l(this,Pr).has(t)},Ja=function(t){var r=[];for(let s of l(this,Je))if(!((s.f&24576)!==0||(s.f&6144)===0)){for(var n=s,o=!1;n.parent!==null;){n=n.parent;var i=n.f;if((i&96)!==0){if(n.wv===t){o=!0;break}n.wv=t}}o||r.push(n)}return Y(this,Je,[]),r},ps=function(){var r;for(var t=this;t!==null;)t=T(r=t,k,Qa).call(r)},Qa=function(){var E,S;if(R=mi=this,l(this,Ut).length>0){for(let x of l(this,Ut)){var t=l(this,Ze).get(x)??0;t<=1?l(this,Ze).delete(x):l(this,Ze).set(x,t-1)}l(this,Ut).length=0}if(ce?.derived_cache.clear(),D&&this.started&&gi!==this.id&&T(this,k,vs).call(this,this.current.keys()),this.started=!0,gi=this.id,l(this,zt).size>0){for(let[x,$]of l(this,zt))T(this,k,yi).call(this,x,$);l(this,zt).clear()}if(g)for(let x of this.current.keys())yo.add(x);this.activate();for(var r=_n=[],n=[],o=xo=[],i=Wa+1;l(this,Je).length>0;){ja++>1e3&&(T(this,k,wo).call(this),Ul());var s=++Wa,a=T(this,k,Ja).call(this,s);_s.push(a),bi.push(s);try{for(let x=0;x<a.length;x++){var f=a[x];(f.f&16384)===0&&T(this,k,ef).call(this,f,r,n,s)}}catch(x){let $=T(this,k,ds).call(this);if($)T(this,k,qt).call(this,n),T(this,k,qt).call(this,r),T(this,k,qt).call(this,l(this,Je)),T(this,k,qt).call(this,o);else{for(let M of l(this,Je))ue(M,1024);for(let M of o)ue(M,1024)}Y(this,Je,[]);for(let M of a)xs(M,0);throw $||this.discard(),x}finally{_s.pop(),bi.pop()}if(l(this,Je).length>0){for(let x of n)l(this,Je).push(x);for(let x of r)l(this,Je).push(x);n.length=0,r.length=0}}if(R=null,o.length>0){var u=Ei.ensure();for(let x of o)(x.f&1024)===0&&u.schedule(x,4096)}if(_n=null,xo=null,this.merge_requests.size>0){let x=Array.from(this.merge_requests,Ke).filter($=>$!==this&&$.linked&&!$.is_fork).sort(($,M)=>$.id-M.id);if(this.merge_requests.clear(),x.length>0){T(this,k,qt).call(this,n),T(this,k,qt).call(this,r);for(var h=this,c=x.length;c--;){var d=x[c];d!==h&&(T(E=d,k,hs).call(E,h),h=d)}return h}}if(T(this,k,ds).call(this)){T(this,k,qt).call(this,n),T(this,k,qt).call(this,r);for(let x of l(this,wr))xs(x,i);return o.length>0?R:null}let p=T(this,k,tf).call(this);if(p)return T(this,k,qt).call(this,n),T(this,k,qt).call(this,r),T(S=p,k,hs).call(S,this),p;if(D&&Br.size>0)for(let x of Br)x.is_ready(this)&&(x.reveal(),x.queue_effects(r));T(this,k,ws).call(this,!0),T(this,k,gs).call(this,l(this,Eo));var w=wi,m=un;try{wi=!0;var _=Xa(n);G&&Ka!==null&&Ka(),Xa(r,_)}finally{wi=w,un=m}l(this,Ln)?.resolve();var y=R;if(l(this,Ze).size===0&&(l(this,Je).length===0||y!==null)&&T(this,k,wo).call(this),D&&this.commit_writes(),y!==null&&ce!==null)for(let[x,$]of ce.reverted_values)y.previous.get(x)?.wv!==$.wv&&ce.reverted_values.delete(x);return y},vs=function(t){if(D){var r=new Set(t),n=new Set;for(let a of r){var o=a.reactions;if(o!==null)for(let f of o){var i=f.f;if((i&2)!==0){(i&1024)!==0&&ue(f,4096),r.add(f);continue}var s=f;n.has(s)||(n.add(s),(i&155648)===0&&!this.is_skipped(s)&&this.schedule(s,4096))}}}},ef=function(t,r,n,o){t.wv=o-1;for(var i=t.first;i!==null;){var s=i.f,a=(s&96)!==0,f=a&&i.wv<o,u=f||(s&139264)!==0||T(this,k,In).call(this,i);if(!u&&i.fn!==null){a?(s&64)!==0&&(i.wv=o-1):(s&4)!==0?r.push(i):D&&(s&16777224)!==0?n.push(i):Fr(i)&&or(i);var h=i.first;if(h!==null){i=h;continue}}for(;i!==null;){var c=i.next;if(c!==null){i=c;break}i=i.parent}}},tf=function(){for(var t=this.prev;t!==null;t=t.prev)if(!t.is_fork&&T(this,k,ms).call(this,t))return t;return null},ms=function(t){for(let r of this.current.keys())if(t.current.has(r))return!0;return!1},hs=function(t){var o;g&&uo(l(t,Je).length===0,"Batch has scheduled effects");for(let i of t.merge_requests)this.merge_requests.add(i);t.merge_requests.clear();for(let[i,s]of t.current){if(!this.previous.has(i)){let a=t.previous.get(i);a&&this.previous.set(i,a)}this.current.set(i,s)}for(let[i,s]of t.async_deriveds){let a=this.async_deriveds.get(i);a&&a!==s&&s.promise.then(a.resolve,a.reject),this.async_deriveds.set(i,s)}for(let[i,s]of t.records??[])if((i.f&16)===0){var r=this.records?.get(i);(this.records??(this.records=new Map)).set(i,s),t.records?.delete(i),So(i,r)}if(t.async_deriveds.clear(),l(t,Ze).size>0){for(let[i,s]of l(t,Ze))l(this,Ze).set(i,(l(this,Ze).get(i)??0)+s);l(t,Ze).clear()}if(l(t,Ut).length>0){for(let i of l(t,Ut))l(this,Ut).push(i);l(t,Ut).length=0}if(l(t,zt).size>0){for(let[i,s]of l(t,zt))T(this,k,xi).call(this,i,s);l(t,zt).clear()}let n=()=>t.discard();this.oncommit(n),this.ondiscard(n),t.merged=this,T(o=t,k,wo).call(o)},xi=function(t,r){(r===2048||l(this,zt).get(t)!==2048)&&l(this,zt).set(t,r)},qt=function(t){for(var r=0;r<t.length;r+=1){var n=t[r],o=n.f&6144;o!==0&&(T(this,k,xi).call(this,n,n.dv===null?4096:o),ue(n,1024))}},rf=function(){var i;if(D){for(let s=Fe;s!==null;s=s.next)if(s!==this){var t=s.id<this.id,r=[];for(let[a,f]of this.current){var n=s.current.get(a);if(n!==void 0)if(t&&f.v!==n.v&&!n.async)s.current.set(a,f);else continue;r.push(a)}if(!(!s.started||s.current.size===0)){var o=!0;for(let a of s.current.keys())if(!this.current.has(a)){o=!1;break}o&&t?s.discard():r.length>0&&(g&&uo(l(s,Je).length===0,"Batch has scheduled effects"),T(i=s,k,vs).call(i,r),hi.add(s))}}this.current.clear(),this.previous.clear()}},gs=function(t){t===null||t.size===0||(ae(()=>{for(let[n,o]of t){if(o===null){n(this);continue}var r=bo();for(let[i,s]of o)r.reverted_values.has(i)&&r.reverted_values.set(i,s);try{n(this)}finally{ce=r.parent}}}),t.clear())},yi=function(t,r){(t.f&2048)===0&&ue(t,r),l(this,Je).push(t)},ws=function(t=!1){var r=this.records;if(r!==null){this.records=null;for(let[o,i]of r){if((o.f&16386)===0){var n=(o.f&4194304)!==0&&$i(i)&&!$i(o);if(t&&!n&&(vi(o,i),(o.f&4194304)!==0))for(let s=Fe;s!==null;s=s.next)s!==this&&!s.records?.has(o)&&s.async_deriveds.get(o)?.reject(Ht);af(o)}So(o,i)}}},nf=function(){if(D){var t=this.prev,r=Fe;t.next=this.next,this.next===null?fn=t:this.next.prev=t,this.prev=null,this.next=r,r.prev=Fe=this,this.id=r.id-1}},wo=function(){if(this.linked){var t=this.prev,r=this.next;t===null?Fe=r:t.next=r,r===null?fn=t:r.prev=t,this.linked=!1,T(this,k,ws).call(this)}};var Qe=Ei,Ka=null;function ql(){for(var e=C??N;e!==null&&(e.f&64)!==0;)e=e.parent;return e!==null&&(e.f&4)===0||_n!==null||ci!==null||R?.is_fork||ut}function Pn(e){return(g||D)&&ql()&&(g&&ga(),D)?e?.():of(e)}function of(e){var t=sn,r=ie!==R?ie:null;sn=!0;try{var n;for(e&&(of(),n=e());;){if(Fa(),R===null)return n;R.flush()}}finally{sn=t,ie=r}}function Ul(){if(g){var e=new Map;for(let r of R.current.keys())for(let[n,o]of r.updated??[]){var t=e.get(n);t||(t={error:o.error,count:0},e.set(n,t)),t.count+=o.count}for(let r of e.values())r.error&&console.error(r.error)}try{ka()}catch(r){g&&xe(r,"stack",{value:""}),ot(r,cs)}}var wi=!1,un=null,gr=null,yr=null;function zl(e){if((e.f&32772)!==4)return!1;for(var t=e.b;t!==null;t=t.parent)if(t.is_pending)return t.defer_effect(e),!0;return!1}function Xa(e,t=null){var r=e.length;if(r===0)return t;for(var n=0;n<r;){var o=e[n++];if((o.f&24576)===0&&!R?.is_skipped(o)&&!zl(o)&&Fr(o)){gr=new Set;var i=Fn;if(or(o),o.edges===null&&o.first===null&&o.nodes===null&&o.teardown===null&&o.ac===null&&ki(o),gr?.size>0){var s=ce;t!==null&&bo(t);var a=yr;yr=new Map(t);try{for(let u of gr){if((u.f&24576)!==0||R?.is_skipped(u))continue;let h=[u],c=u.parent;for(;c!==null;)gr.has(c)&&(gr.delete(c),h.push(c)),c=c.parent;for(let d=h.length-1;d>=0;d--){let p=h[d];(p.f&24576)!==0||R?.is_skipped(p)||or(p)}}}finally{yr=a,gr?.clear(),ce=s}}if(Fn!==i&&R!==null&&un!==null)for(let u of un){var f=R.current.get(u);f!==void 0&&f.wv>i&&(t??(t=new Map)).set(u,f)}}un?.clear()}return gr=null,t}function Gl(e,t){for(var r=e.next;r!==null&&(r.is_fork||!r.current.has(t));)r=r.next;return r}function jl(e,t){ko(),e.v=t.v,e.wv=t.wv,e.f=t.e?e.f|8388608:e.f&-8388609,(e.f&2)!==0&&(e.f|=67108864,Ir(e))}var Bn=!1;function sf(e){var t=F,r=lt,n=ie;F=lt=ie=null;try{return e()}finally{F=t,lt=r,ie=n}}function xs(e,t){if(!(t!==0&&(e.f&32)!==0&&e.wv<t)){ue(e,1024);for(var r=e.first;r!==null;)xs(r,t),r=r.next}}var No=null;function Ct(e,t){return e.label=t,Ai(e.v,t),e}function Ai(e,t){var r;try{r=e?.[Xo]}catch{return e}return r?.call(e,t),e}var hr=new Set;function as(e){hr=e}var Si=0;function ff(){Si++}function lf(){--Si===0&&hr.size>0&&Es()}function ht(e,t){var r={f:0,v:e,reactions:null,equals:ni,rv:0,wv:0};return g&&Ft&&(r.created=t??Pt("created at"),r.updated=null,r.set_during_effect=!1,r.trace=null),r}function Vr(e,t){let r=ht(e,t);return di(r),r}function Hr(e,t=!1,r=!0){var o;let n=ht(e);return t||(n.equals=ii),Mr&&r&&W!==null&&W.l!==null&&((o=W.l).s??(o.s=[])).push(n),n}function Ro(e){C!==null&&(!dt||(C.f&131072)!==0)&&Vt()&&(C.f&4325394)!==0&&(Ot===null||!Ot.has(e))&&Da()}function Er(e,t,r=!1){return Ro(e),$r(e,t,r)}function $r(e,t,r=!1){let n=r?ir(t):t;return g&&Ai(n,e.label),qr(e,n,xo)}function qr(e,t,r=null){var n=e.equals(t)&&(e.f&8388608)===0,o=F?.get(e);if(!n||o!==void 0&&(o.e||!e.equals.call(o,t))){var i=Qe.ensure();if((e.f&67110914)===2050&&Cn(e),i.capture(e,t,n,!1,r),g){if(Ft||N!==null){e.updated??(e.updated=new Map),yo.add(e);let s=(e.updated.get("")?.count??0)+1;if(e.updated.set("",{error:null,count:s}),Ft||s>5){let a=Pt("updated at");if(a!==null){let f=e.updated.get(a.stack);f||(f={error:a,count:0},e.updated.set(a.stack,f)),f.count++}}}N!==null&&(e.set_during_effect=!0)}Vt()&&N!==null&&(N.f&1024)!==0&&(N.f&96)===0&&($t===null?uf([e]):$t.push(e))}else ut&&bs(e);return t}function Es(){sf(Xl)}function Xl(){for(let e of hr){(e.f&1024)!==0&&ue(e,4096);let t;try{t=Fr(e)}catch{t=!0}t&&or(e)}hr.clear()}function Ss(e){$r(e,e.v+1)}var Zl=/^[a-zA-Z_$][a-zA-Z_$0-9]*$/;function ks(e){return(F?.get(e)??e).v}function cf(e){var t=ut&&!Bn&&e.wv<=Vn?ce?.reverted_values.get(e):void 0;return(t??F?.get(e)??e).v}function ir(e){if(typeof e!="object"||e===null||vt in e||Ko in e)return e;let t=tn(e);if(t!==Ki&&t!==da)return e;var r=new Map,n=cr(e),o=Vr(0),i=g&&Ft?Pt("created at"):null,s=Ur,a=d=>{if(Ur===s)return d();var p=C,w=Ur;ke(null),As(s);var m=d();return ke(p),As(w),m};n&&(r.set("length",Vr(e.length,i)),g&&(e=Ql(e)));var f="";let u=!1;function h(d){if(!u){u=!0,f=d,Ct(o,"".concat(f," version"));for(let[p,w]of r)Ct(w,Co(f,p));u=!1}}var c=(d,p)=>a(()=>{var w=p?.writable?p.value:oe,m=Vr(w,i);try{m.v=ir(w)}catch{}return g&&Ct(m,Co(f,d)),m});return new Proxy(e,{defineProperty(d,p,w){(!("value"in w)||w.configurable===!1||w.enumerable===!1||w.writable===!1)&&Ca(),Ro(o);var m=r.get(p);return m===void 0?a(()=>{var _=Vr(w.value,i);return r.set(p,_),g&&typeof p=="string"&&Ct(_,Co(f,p)),_}):$r(m,w.value,!0),!0},deleteProperty(d,p){Ro(o);var w=r.get(p);return w===void 0&&p in d&&(w=c(p,Ge(d,p)),r.set(p,w)),w!==void 0&&($r(w,oe),Ss(o)),!0},get(d,p,w){if(p===vt)return e;if(g&&p===Xo)return h;var m=r.get(p),_=p in d;if(m===void 0&&(!_||Ge(d,p)?.writable)&&(m=a(()=>{var E=ir(_?d[p]:oe),S=Vr(E,i);return g&&Ct(S,Co(f,p)),S}),r.set(p,m)),m!==void 0){var y=v(m);return y===oe?void 0:y}return Reflect.get(d,p,w)},getOwnPropertyDescriptor(d,p){this.has?.(d,p);var w=Reflect.getOwnPropertyDescriptor(d,p),m=r.get(p);if(m!==void 0){var _=v(m);if(_===oe)return;if(w&&"value"in w)w.value=_;else return{enumerable:!0,configurable:!0,value:_,writable:!0}}return w},has(d,p){if(p===vt)return!0;var w=r.get(p),m=w===void 0&&Reflect.has(d,p);if(w!==void 0||(N!==null||C!==null)&&(!m||Ge(d,p)?.writable)){w===void 0&&(w=a(()=>{var y=m?ir(d[p]):oe,E=Vr(y,i);return g&&Ct(E,Co(f,p)),E}),r.set(p,w));var _=v(w);return _!==oe}return m},set(d,p,w,m){Ro(o);var _=r.get(p),y=p in d;if(n&&p==="length")for(var E=w;E<ks(_);E+=1){var S=r.get(E+"");S===void 0&&E in d&&(S=c(E+"",Ge(d,E)),r.set(E+"",S)),S!==void 0&&$r(S,oe)}var x=Ge(d,p);if(_===void 0)(!y||x?.writable)&&(_=c(p,x),$r(_,ir(w)),r.set(p,_));else{y=ks(_)!==oe;var $=a(()=>ir(w));$r(_,$)}if(x?.set&&x.set.call(m,w),!y){if(n&&typeof p=="string"){var M=r.get("length"),ne=Number(p);Number.isInteger(ne)&&ne>=ks(M)&&$r(M,ne+1)}Ss(o)}return!0},ownKeys(d){v(o);var p=Reflect.ownKeys(d).filter(_=>{var y=r.get(_);return y===void 0||cf(y)!==oe});for(var[w,m]of r)cf(m)!==oe&&!(w in d)&&p.push(w);return p},setPrototypeOf(){Oa()}})}function Co(e,t){return typeof t=="symbol"?"".concat(e,"[Symbol(").concat(t.description??"",")]"):Zl.test(t)?"".concat(e,".").concat(t):/^\d+$/.test(t)?"".concat(e,"[").concat(t,"]"):"".concat(e,"['").concat(t,"']")}function Ni(e){try{if(e!==null&&typeof e=="object"&&vt in e)return e[vt]}catch{}return e}var Jl=new Set(["copyWithin","fill","pop","push","reverse","shift","sort","splice","unshift"]);function Ql(e){return new Proxy(e,{get(t,r,n){var o=Reflect.get(t,r,n);return Jl.has(r)?function(...i){ff();try{return o.apply(this,i)}finally{lf()}}:o}})}function _f(){let e=Array.prototype,t=Array.__svelte_cleanup;t&&t();let{indexOf:r,lastIndexOf:n,includes:o}=e;e.indexOf=function(i,s){let a=r.call(this,i,s);if(a===-1){for(let f=s??0;f<this.length;f+=1)if(Ni(this[f])===i){ti("array.indexOf(...)");break}}return a},e.lastIndexOf=function(i,s){let a=n.call(this,i,s??this.length-1);if(a===-1){for(let f=0;f<=(s??this.length-1);f+=1)if(Ni(this[f])===i){ti("array.lastIndexOf(...)");break}}return a},e.includes=function(i,s){let a=o.call(this,i,s);if(!a){for(let f=0;f<this.length;f+=1)if(Ni(this[f])===i){ti("array.includes(...)");break}}return a},Array.__svelte_cleanup=()=>{e.indexOf=r,e.lastIndexOf=n,e.includes=o}}var Ns,df,Rs,pf=ts,vf=ts;function mf(){if(Ns===void 0){Ns=window,df=document;var e=Element.prototype,t=Node.prototype,r=Text.prototype;pf=Ge(t,"firstChild").get,vf=Ge(t,"nextSibling").get,Xi(e)&&(e[io]=void 0,e[Zo]=null,e[Ji]=void 0,e.__e=void 0),Xi(r)&&(r[so]=void 0),g&&(Rs=/Firefox/.test(navigator.userAgent),xe(e,"__svelte_meta",{value:null,enumerable:!1,writable:!0,configurable:!0}),_f())}}function Cs(e){return b?b.createText(e):document.createTextNode(e)}function Hn(){return b?b.createText(""):document.createTextNode("")}function et(){return b?b.createComment(""):document.createTextNode("")}function Pe(e){return b?b.getFirstChild(e):pf.call(e)}function $e(e){return b?b.getNextSibling(e):vf.call(e)}function j(e,t){if(!A)return Pe(e);var r=Pe(O);if(r===null)r=se(O,Hn());else if(t&&ye(r)!==Dr){var n=Hn();return Ue(r,n),Z(n),n}return t&&Io(r),Z(r),r}function sr(e,t=!1){if(!A){var r=Pe(e);return eu(r)&&nt(r)===""?$e(r):r}if(t){if(ye(O)!==Dr){var n=Hn();return O&&Ue(O,n),Z(n),n}Io(O)}return O}function X(e,t=!1){if(!A)return Pe(e);var r=j(e,t);return H(e),r}function I(e,t=1,r=!1){let n=A?O:e;for(var o;t--;)o=n,n=$e(n);if(!A)return n;if(r){if(ye(n)!==Dr){var i=Hn();return n===null?o&&tu(o,i):Ue(n,i),Z(i),i}Io(n)}return Z(n),n}function Oo(e){if(b){for(var t=b.getFirstChild(e);t!==null;){var r=b.getNextSibling(t);b.remove(t),t=r}return}e.textContent=""}function Do(){if(!D&&yr===null)return!1;var e=N.f;return(e&32768)!==0}function ar(e,t,r){return b?b.createElement(e):t==null||t===fo?r?document.createElement(e,{is:r}):document.createElement(e):r?document.createElementNS(t,e,{is:r}):document.createElementNS(t,e)}function Dt(){return b?b.createFragment():document.createDocumentFragment()}function Mo(e=""){return b?b.createComment(e):document.createComment(e)}function zr(e,t,r=""){if(b){b.setAttribute(e,t,r);return}if(t.startsWith("xlink:")){e.setAttributeNS("http://www.w3.org/1999/xlink",t,r);return}return e.setAttribute(t,r)}function Io(e){if(b||e.nodeValue.length<65536)return;let t=e.nextSibling;for(;t!==null&&ye(t)===Dr;)t.remove(),e.nodeValue+=t.nodeValue,t=e.nextSibling}function eu(e){return b?!!e&&ye(e)===rt:e instanceof Comment}function ye(e){if(e!=null){if(b){let t=b.getNodeType(e);return pa[t]}return e.nodeType}}function dn(e){return b?"":e.nodeName}function pn(e){return b?b.getLastChild(e):e.lastChild}function qn(e){return b?b.getParent(e):e.parentNode}function se(e,t){return b?(b.insert(e,t,null),t):e.appendChild(t)}function Ue(e,t){if(b){var r=b.getParent(e);b.insert(r,t,e);return}e.before(t)}function tu(e,t){if(b){var r=b.getParent(e),n=b.getNextSibling(e);b.insert(r,t,n);return}e.after(t)}function vr(e){if(b){b.remove(e);return}e.remove()}function Os(e,t){return b?(b.remove(t),t):e.removeChild(t)}function hf(e,t){if(b){b.setText(e,t);return}e.nodeValue=t}function nt(e){return b?b.getText(e):e.nodeValue}function Gr(e,t){return b?b.getAttribute(e,t):e.getAttribute(t)}function jr(e,t){if(b){b.removeAttribute(e,t);return}e.removeAttribute(t)}function gf(e,t){return b&&$a("importNode"),document.importNode(e,t)}function wf(e,t,r){e.classList.toggle(t,r)}var Ds=new WeakMap;function xf(e){var t=N;if(t===null)return e;if(g&&e instanceof Error&&!Ds.has(e)&&Ds.set(e,ru(e,t)),(t.f&32768)===0&&(t.f&4)===0)throw g&&!t.parent&&e instanceof Error&&yf(e),e;ot(e,t)}function ot(e,t){if(e===yt)throw e;if(!(t!==null&&(t.f&16384)!==0)){for(;t!==null;){if((t.f&128)!==0&&(t.f&33570816)===0){if((t.f&32768)===0)throw e;try{t.b.error(e);return}catch(r){e=r}}t=t.parent}throw g&&e instanceof Error&&yf(e),e}}function ru(e,t){let r=Ge(e,"message");if(!(r&&!r.configurable)){for(var n=Rs?"  ":"	",o="\n".concat(n,"in ").concat(t.fn?.name||"<unknown>"),i=t.ctx;i!==null;)o+="\n".concat(n,"in ").concat(i.function?.[Rt].split("/").pop()),i=i.p;return{message:e.message+"\n".concat(o,"\n"),stack:e.stack?.split("\n").filter(s=>!s.includes("svelte/src/internal")).join("\n")}}}function yf(e){let t=Ds.get(e);t&&(xe(e,"message",{value:t.message}),xe(e,"stack",{value:t.stack}))}function nu(e,t){var r=t.last;r===null?t.last=t.first=e:(r.next=e,e.prev=r,t.last=e)}function Tr(e,t){var r=N;if(g)for(;r!==null&&(r.f&131072)!==0;)r=r.parent;r!==null&&(r.f&8192)!==0&&(e|=8192);var n={ctx:W,deps:null,dv:null,edges:null,nodes:null,f:e|2048|512,first:null,fn:t,last:null,next:null,parent:r,b:r&&r.b,prev:null,teardown:null,wv:0,ac:null,r:b};g&&(n.component_function=Yt);var o=n;if((e&4)!==0)_n!==null?_n.push(n):Qe.ensure().schedule(n,2048);else if(t!==null){try{or(n)}catch(s){throw we(n),s}o.edges===null&&o.teardown===null&&o.nodes===null&&o.first===o.last&&(o.f&524288)===0&&(o=o.first,(e&16)!==0&&(e&65536)!==0&&o!==null&&(o.f|=65536))}if(o!==null&&(o.parent=r,r!==null&&nu(o,r),C!==null&&(C.f&2)!==0&&(e&64)===0)){var i=C;(i.effects??(i.effects=[])).push(o)}return n}function Yn(){return C!==null&&!dt}function Le(e){let t=Tr(8,null);return ue(t,1024),t.teardown=e,t}function Ba(e){return Tr(4,e)}var ys=!1;function Ri(e){Qe.ensure();let t=Tr(524352,e);return()=>{we(t)}}function Ef(e){Qe.ensure();let t=Tr(524352,e);return(r={})=>new Promise(n=>{r.outro?Sr(t,()=>{we(t),n(void 0)}):(we(t),n(void 0))})}function is(e){return Tr(4718592,e)}function pt(e,t=0){return Tr(8|t,e)}function Ae(e,t=[],r=[],n=[]){ui(n,t,r,o=>{Tr(8,()=>{e(...o.map(v))})})}function st(e,t=0){var r=Tr(16|t,e);return g&&(r.dev_stack=Bt),r}function me(e){return Tr(524320,e)}function Ls(e){var t=e.teardown;if(t!==null){e.teardown=null;let r=ut,n=Vn,o=ce,i=C;Ms(!0),ke(null);try{t.call(null)}catch(s){ot(s,e.parent)}finally{Ms(r,n),Ti(o),ke(i)}}}function mo(e,t=!1){var r=e.first;for(e.first=e.last=null;r!==null;){ho(r);var n=r.next;(r.f&64)!==0?Tf(r):we(r,t),r=n}}function $f(e){for(var t=e.first;t!==null;){var r=t.next;(t.f&64)!==0?(ki(t),Tf(t)):(t.f&32)===0&&we(t),t=r}}function Tf(e){e.parent=e.prev=e.next=null,Za(e)}function we(e,t=!0){var r=!1,n=G?De(e.r):null;try{(t||(e.f&262144)!==0)&&e.nodes!==null&&e.nodes.end!==null&&(Sf(e.nodes.start,e.nodes.end),r=!0),e.f|=33554432,mo(e,t&&!r),go(e);var o=e.nodes&&e.nodes.t;if(o!==null)for(let s of o)s.stop();Ls(e)}finally{G&&Me(n)}e.f^=33554432,e.f|=16384;var i=e.parent;i!==null&&i.first!==null&&ki(e),g&&(e.component_function=null),e.next=e.prev=e.teardown=e.ctx=e.deps=e.dv=e.edges=e.fn=e.nodes=e.ac=e.b=e.r=null}function Sf(e,t){for(;e!==null;){var r=e===t?null:$e(e);vr(e),e=r}}function ki(e){var t=e.parent,r=e.prev,n=e.next;r!==null&&(r.next=n),n!==null&&(n.prev=r),t!==null&&(t.first===e&&(t.first=n),t.last===e&&(t.last=r))}function Sr(e,t,r=!0){var n=[];e.f|=256,kf(e,n,!0);var o=()=>{r&&we(e),t&&t()},i=n.length;if(i>0){var s=ce,a=()=>{if(!--i){var u=ce;try{s&&(s.derived_cache.clear(),Ti(s)),o()}finally{s&&Ti(u)}}};for(var f of n)f.out(a)}else o()}function kf(e,t,r){if((e.f&8192)===0){e.f^=8192;var n=e.nodes&&e.nodes.t;if(n!==null)for(let a of n)(a.is_global||r)&&t.push(a);for(var o=e.first;o!==null;){var i=o.next;if((o.f&64)===0){var s=(o.f&65536)!==0||(o.f&32)!==0&&(e.f&16)!==0;kf(o,t,s?r:!1)}o=i}}}function Un(e){e.f&=-257,Af(e,!0)}function Af(e,t){if((e.f&256)===0&&(e.f&8192)!==0){e.f^=8192;var r=D&&(e.f&128)!==0&&e.b?.is_pending;((e.f&1024)===0||r)&&Qe.ensure().schedule(e,4096);for(var n=e.first;n!==null;){var o=n.next,i=(n.f&65536)!==0||(n.f&32)!==0;Af(n,i?t:!1),n=o}var s=e.nodes&&e.nodes.t;if(s!==null)for(let a of s)(a.is_global||t)&&a.in()}}function zn(e,t){if(e.nodes){var r=G?De(e.r):null;try{for(var n=e.nodes.start,o=e.nodes.end;n!==null;){var i=n===o?null:$e(n);se(t,n),n=i}}finally{G&&Me(r)}}}var Nf=null;function Gn(e){var t=C,r=N;ke(null),Ce(null);try{return e()}finally{ke(t),Ce(r)}}var ut=!1,Vn=0;function Ms(e,t=Fn){ut=e,Vn=t}var Of={v:void 0,wv:0,e:!1,assigned:!1},C=null,dt=!1;function ke(e){C=e}var N=null;function Ce(e){N=e}var Ot=null;function di(e){C!==null&&(!D&&(C.f&2097152)!==0||(C.f&2)!==0)&&(Ot??(Ot=new Set)).add(e)}var fe=null,ct=0,mn=null,$t=null;function uf(e){$t=e}var Fn=1,vn=0,Ur=vn;function As(e){Ur=e}var fr=0,at=null,Mn=0;function ko(){fr!==0&&(at?.clear(),Mn++)}function su(){fr=0,at=null}function za(e){if(at!==null){var t=at.get(e);if(t&&t.entry.wv===t.wv)return t.entry}}function Ga(e,t,r){at!==null&&r===Mn&&at.set(e,{entry:t,wv:t.wv})}function Ao(e=!1){return e||ko(),++Fn}function $s(e){return F===null?(On(e),e.wv):(e.f&2)!==0?Dn(e).wv:(F.get(e)??e).wv}function vo(e,t){if(e!==null){fr!==0&&F!==null&&(fr+=t.length,fr>1e5&&(at??(at=new Map)));for(var r=0;r<t.length;r++)if($s(e[r])!==t[r])return!1}return!0}function pi(e,t,r=null){if(e!==null)for(var n=0;n<e.length;n++){var o=e[n];if((o.f&2)===0){if($s(o)>t)return!0;continue}var i=o;if(F===null?On(o):i=Dn(o),i.wv>t){var s=i===o?(o.f&67108864)!==0:!("dv"in i);if(s)return!0;if(r===null)r=new Set;else if(r.has(i))continue;if(pi(i.deps,t,r))return!0;r.add(i)}}return!1}function Ts(e){return(e.f&4194320)!==0&&ie?.get_record(e)||e}function Fr(e){var t=e.f;if((t&6144)===0)return!1;if((t&67108864)!==0){if(pi(e.deps,e.wv))return!0}else{if((t&2048)!==0)return!0;var r=Ts(e),n=r.deps,o=r.dv;if(o===null)return!0;if(F===null){var i=fr!==0,s=Mn;if(i&&(fr+=o.length,fr>1e5&&(at??(at=new Map),(t&512)===0&&at.get(e)===null)))return!1;for(var a=0,f=o.length;a<f;a++){var u=n[a];if(On(u),u.wv!==o[a])return!0}i&&(t&514)===2&&s===Mn&&at?.set(e,null)}else if(!vo(n,o))return!0}return(t&512)!==0&&ue(e,1024),!1}function Df(e,t,r){var n=e.reactions;if(n!==null&&!(!D&&Ot!==null&&Ot.has(e)))for(var o=r===void 0?2048:4096,i=0;i<n.length;i++){var s=n[i];if((s.f&2)!==0){var a=s;if(r??(r=new Set),r.has(a))continue;r.add(a),Df(a,t,r)}else t===s&&Qe.ensure().schedule(t,o)}}var _t=null,Gt=!1;function Wr(e){Gt&&e&&Gn(()=>e.abort(En))}function So(e,t,r=!1){if(!(!Gt||!t?.ac)){for(var n=Fe;n!==null;n=n.next)if(n.records?.get(e)===t&&!(r&&(n===ie||Fs(R,n))))return;Wr(t.ac),t.ac=null}}function au(e,t){var r=R,n=(t&2)!==0;if(!(n&&ut&&!Bn)){var o=r===null||!r.is_fork;So(e,ie?.records?.get(e),!0),(n?F===null||o&&$i(e):o)&&Wr(e.ac);for(var i=Fe;i!==null;i=i.next)Fs(r,i)&&So(e,i.records?.get(e),!0)}}function Mf(e){Wr(e.ac),e.ac=_t}function $i({deps:e,dv:t}){return t===null||t.some((r,n)=>e[n].wv!==r)}function Fs(e,t){return e!==null&&!e.is_fork&&!t.is_fork&&t.id<e.id&&(F===null||t.previous.size===0||e.folded.includes(t))}function ho(e){if(!Gt||(e.f&134217728)===0)return!1;e.f^=134217728,Wr(e.ac),e.ac=null;for(var t=Fe;t!==null;t=t.next){var r=t.records?.get(e);r?.ac&&(Wr(r.ac),r.ac=null)}return!0}function fu(e){return(e&4194304)===0&&(e&32784)!==32784?!1:ie!==null&&ie===R}function ls(e){let t=R;var r=fe,n=ct,o=mn,i=$t,s=C,a=Ot,f=W,u=dt,h=Ur,c=e.f;fe=null,ct=0,mn=null,$t=null,C=(c&96)===0?e:null,Ot=null,mr(e.ctx),dt=!1,Ur=++vn;var d=_t;_t=null,Gt&&(c&134217728)!==0&&au(e,c);try{e.f|=2097152;var p=e.fn,w=p();if(e.f|=32768,Cf(e,c,w,!1),Vt()&&$t!==null&&!dt&&(fe!==null||ct>0)&&(e.f&6146)===0)for(var m=0;m<$t.length;m++)Df($t[m],e);if(s!==null&&s!==e){if(vn++,s.deps!==null)for(let E=0;E<n;E+=1)s.deps[E].rv=vn;if(r!==null)for(let E of r)E.rv=vn;$t!==null&&(i===null?i=$t:i.push(...$t))}return w}catch(E){var _=E;try{_=xf(E)}finally{Cf(e,c,_,_===E)}return _}finally{var y=_t?.signal;Gt&&t!==null&&y!==void 0&&y.addEventListener("abort",()=>{if(R!==null){let E=Ke(t);E!==R&&E.linked&&!E.is_fork&&R.merge_requests.add(E)}}),e.f^=2097152,fe=r,ct=n,mn=o,$t=i,C=s,Ot=a,mr(f),dt=u,Ur=h,_t=d}}function Cf(e,t,r,n){var o=e.deps,i=ct+(fe===null?0:fe.length),s=e.dv;if((e.f&16384)!==0){Wr(_t);return}if(Gt&&_t!==null&&(e.f&134217728)===0&&(Wr(_t),_t=null),(t&2)!==0&&ut&&!Bn){for(var a=0,f=0;f<i;f++){var u=f<ct?o[f]:fe[f-ct];a=Math.max(a,Vf(u))}Of={v:r,wv:a,e:n,assigned:(t&67108864)!==0};return}if((t&2)!==0&&F===null&&Fe!==null&&Fe.next!==null&&Lf(e,t),fe===null&&F===null&&s!==null&&i===o?.length&&e.edges===o&&(t&4194320)===0){for(var h=0;h<i;h++)s[h]=o[h].wv;s.length!==i&&(s.length=i),(t&2)!==0&&If(e,r,n),Gt&&(e.ac||_t)&&Mf(e);return}lu(e,t,i,r,n)}function If(e,t,r){var n=e.f&-67108865;(r||(n&8388608)!==0||!e.equals(t))&&(e.v=t,e.wv=Ao(!0),n=r?n|8388608:n&-8388609),e.f=n,Ir(e)}function lu(e,t,r,n,o){var i=fu(t);if(F!==null&&(t&2)!==0){var s=F.get(e);s!==void 0&&s.wv!==e.wv&&(i=!0)}var a=e.deps,f=a;(fe!==null||ct!==a?.length)&&(f=ct===0?fe:a.slice(0,ct).concat(fe??[]));for(var u=!i&&F===null&&e.dv!==null?e.dv:[],h=0;h<r;h++){var c=f[h];u[h]=uu(c),F!==null&&(t&2)!==0&&(u[h]!==c.wv||(c.f&1026)===2)&&(i=!0)}u.length!==r&&(u.length=r),!i&&F!==null&&(t&2)!==0&&Lf(e,t);var d=i||Ff(e),p=Yn()&&(e.f&512)!==0,w=e.edges;if(i&&w!==null){if(fe!==null){e.edges=w=w.slice();for(c of fe)_r.call(w,c)||(w.push(c),p&&(c.reactions??(c.reactions=[])).push(e))}}else if(!d&&w===a){if(w!==null)for(h=ct;h<w.length;h++)Ci(e,w[h]);if(p&&fe!==null)for(c of fe)(c.reactions??(c.reactions=[])).push(e);e.edges=f}else{var m=new Set(f);if(d)for(var _=Fe;_!==null;_=_.next)for(c of _.records?.get(e)?.deps??[])m.add(c);var y=d?Array.from(m):f;for(c of w??[])m.delete(c)||Ci(e,c);if(p)for(c of m)(c.reactions??(c.reactions=[])).push(e);e.edges=y}if(i){var E=ie;(E.records??(E.records=new Map)).set(e,(t&2)!==0?{deps:f,dv:u,v:n,e:o,wv:cu(e,E,n,o),ac:_t}:{deps:f,dv:u,ac:_t})}else e.deps=f,e.dv=u,Gt&&(e.ac||_t)&&Mf(e),(t&2)!==0&&(If(e,n,o),ie?.records?.delete(e))}function Lf(e,t){var r=e.dv;if(!(r===null||r.length===0||(t&67108864)!==0)){for(var n,o=Gt?e.ac:null,i=o!==null&&R!==null&&R.is_fork&&!o.signal.aborted,s=Fe;s!==null;s=s.next)s!==ie&&!s.records?.has(e)&&(o===null||i||Fs(R,s))&&(n??(n={deps:e.deps,dv:r.slice(),v:e.v,wv:e.wv,e:(t&8388608)!==0}),(s.records??(s.records=new Map)).set(e,n));i&&n!==void 0&&(n.ac=o,e.ac=null)}}function uu(e){if(F===null)return e.wv;if((e.f&2)!==0){var t=lt,r=t.get(e);return r!==void 0?r.wv:mn?.get(e)??-1}return(F.get(e)??e).wv}function cu(e,t,r,n){if(!n){var o=t.get_record(e);if(o!==void 0&&!o.e&&e.equals.call(o,r))return o.wv;if((e.f&8388608)===0&&e.equals(r))return e.wv}return Ao(!0)}function vi(e,t){if(e.deps=t.deps,e.dv=(e.f&2)!==0?t.dv.slice():t.dv,(e.f&2)!==0){var r=e;r.v=t.v,r.wv=t.wv,r.f=(t.e?r.f|8388608:r.f&-8388609)&-67108865,Ir(r)}Gt&&Wr(e.ac),e.ac=t.ac??null,t.ac=null}function Ff(e){for(var t=Fe;t!==null;t=t.next)if(t.records?.has(e))return!0;return!1}function af(e){var t=e.edges,r=e.deps;if(!(t===r||Ff(e))){for(var n of t)(r===null||!_r.call(r,n))&&Ci(e,n);e.edges=r}}function Pf(e,t){var r=e.reactions??(e.reactions=[]);_r.call(r,t)||r.push(t)}function Ci(e,t){let r=t.reactions;if(r!==null){var n=_a.call(r,e);if(n!==-1){var o=r.length-1;o===0?r=t.reactions=null:(r[n]=r[o],r.pop())}}if(r===null&&(t.f&2)!==0&&(fe===null||!_r.call(fe,t))){var i=t;if((i.f&512)!==0&&(i.f^=512,lt?.delete(i)),i.v!==oe&&Ir(i),Gt&&ho(i)){ko(),ue(i,2048),i.dv=null;for(var s=Fe;s!==null;s=s.next)s.records?.delete(i);lt?.delete(i)}Ua(i),go(i)}}function go(e){var t=e.edges;if(t!==null)for(var r=0;r<t.length;r++)Ci(e,t[r])}function or(e){var t=e.f;if((t&16384)===0){ue(e,1024);var r=N;N=e;var n=G?De(e.r):null;if(g){var o=Yt;si(e.component_function);var i=Bt;An(e.dev_stack??Bt)}try{if((t&16777232)!==0?$f(e):mo(e),Ls(e),(e.f&16384)!==0)return;var s=ls(e);if(e.teardown=typeof s=="function"?s:null,(t&96)===0&&(e.wv=Fn),g&&Ft&&(e.f&2048)!==0&&e.edges!==null)for(var a of e.edges)a.set_during_effect&&(a.wv=Ao(),a.set_during_effect=!1)}finally{N=r,G&&Me(n),g&&(si(o),An(i))}}}function v(e){var t=e.f,r=(t&2)!==0,n=!1;Nf?.add(e);var o=null;if(C!==null&&!dt){var i=N!==null&&(N.f&16384)!==0;if(!i&&(Ot===null||!Ot.has(e))){n=r&&(e.f&512)===0&&(C.f&512)!==0;var s=C.deps;if((C.f&2097152)!==0)e.rv<vn&&(e.rv=vn,fe===null&&s!==null&&s[ct]===e?ct++:fe===null?fe=[e]:fe.push(e));else{o=C;var a=C.edges;(a===null||!_r.call(a,e))&&(C.edges=a===null?[e]:[...a,e]),Pf(e,C)}}}if(g){if(!dt&&ie===null&&mt&&!mt.warned&&(C===null||(C.f&2097152)===0)&&(mt.effect.f&2097152)===0&&!mt.effect_deps.has(e)){mt.warned=!0,va(e.label);var f=Pt("traced at");f&&console.warn(f)}if(po.delete(e),Ft&&!dt&&No!==null&&C!==null&&No.reaction===C){if(e.trace)e.trace();else if(f=Pt("traced at"),f){var u=No.entries.get(e);u===void 0&&(u={traces:[]},No.entries.set(e,u));var h=u.traces[u.traces.length-1];f.stack!==h?.stack&&u.traces.push(f)}}}if(ut&&!Bn){var c=Yf(e);if(c!==void 0){if(c.e)throw c.v;return c.v}}var d;if(r){var p=e,w=(p.f&32768)===0;if(n&&(p.f|=512),(t&512)===0&&!w&&fr===0){fr=1;try{F===null?On(p):d=Dn(p)}finally{su()}}else F===null?On(p):d=Dn(p);if(d!==void 0&&(p.f&512)===0&&C!==null&&!dt&&(C.f&2097152)!==0){var m=(mn??(mn=new Map)).get(p);mn.set(p,m===void 0||m===d.wv?d.wv:-1)}n&&!w&&(fs(p),Bf(p))}else F!==null&&(d=F.get(e));if(o!==null&&_u(o,e,d===void 0?e.wv:d.wv),d!==void 0&&d!==e){if(d.e)throw d.v;return d.v}if((e.f&8388608)!==0)throw e.v;return e.v}function _u(e,t,r){var n=Ts(e),o=n.deps;n.dv!==null&&(o===null||!_r.call(o,t))&&(n.deps=o===null?[t]:[...o,t],n.dv.push(r))}function Bf(e){if(e.f|=512,e.edges!==null)for(let t of e.edges)Pf(t,e),(t.f&2)!==0&&(t.f&512)===0&&(fs(t),Bf(t))}function Yf(e){var t=e.wv>Vn?void 0:ce?.reverted_values.get(e);if((e.f&2)===0)return t;var r=e,n=(ce??bo()).derived_cache,o=n.get(r);if(o!==void 0)return o;var i=t??F?.get(r),s=i===void 0?(r.f&67108864)!==0:i.assigned,a=i===void 0&&!s?r.dv:null,f=r.deps??[],u=s||a!==null,h=a?.length??f.length;i??(i={v:r.v,wv:r.wv,e:(r.f&8388608)!==0,assigned:(r.f&67108864)!==0});for(var c=0;u&&c<h;c++){var d=Vf(f[c]);u=a===null?d<=i.wv:d===a[c]}return u?o=i:(Cn(r),o=Of,i.wv<o.wv&&!i.e&&!o.e&&r.equals.call(i,o.v)&&(o.wv=i.wv)),n.set(r,o),o}function Vf(e){return(Yf(e)??F?.get(e)??e).wv}function ae(e){var t=dt;try{return dt=!0,e()}finally{dt=t}}var pu=["allowfullscreen","async","autofocus","autoplay","checked","controls","default","disabled","formnovalidate","indeterminate","inert","ismap","loop","multiple","muted","nomodule","novalidate","open","playsinline","readonly","required","reversed","seamless","selected","webkitdirectory","defer","disablepictureinpicture","disableremoteplayback"];var em=[...pu,"formNoValidate","isMap","noModule","playsInline","readOnly","value","volume","defaultValue","defaultChecked","srcObject","noValidate","allowFullscreen","disablePictureInPicture","disableRemotePlayback"];var vu=["touchstart","touchmove"];function Hf(e){return vu.includes(e)}var mu=["$state","$state.raw","$derived","$derived.by"],tm=[...mu,"$state.eager","$state.snapshot","$props","$props.id","$bindable","$effect","$effect.pre","$effect.tracking","$effect.root","$effect.pending","$inspect","$inspect().with","$inspect.trace","$host"];var Oi=Symbol("events"),Ps=Symbol("propagation stopped at"),gu=new Set,Uf=new Set;var Di=new Map;function Vs(e){var t=new Set,r=n=>{for(var o=0;o<n.length;o++){var i=n[o];if(!t.has(i)){t.add(i);var s=Hf(i);for(let u of[e,document]){var a=Di.get(u);a===void 0&&(a=new Map,Di.set(u,a));var f=a.get(i);f===void 0?(u.addEventListener(i,zf,{passive:s}),a.set(i,1)):a.set(i,f+1)}}}};return r(bn(gu)),Uf.add(r),()=>{for(var n of t)for(let s of[e,document]){var o=Di.get(s),i=o.get(n);--i==0?(s.removeEventListener(n,zf),o.delete(n),o.size===0&&Di.delete(s)):o.set(n,i)}Uf.delete(r)}}var Bs=null,Ys=!1;function zf(e){var t=this,r=e.cancelBubble;if(!(r&&e[Ps]===t)){r||delete e[Ps];var n=t.ownerDocument,o=e.type,i=e.composedPath?.()||[],s=i[0]||e.target;Bs=e,Ys||(Ys=!0,setTimeout(()=>{Ys=!1,Bs=null}));var a=0,f=Bs===e&&e[Oi];if(f){var u=i.indexOf(f);if(u!==-1&&(t===document||t===window)){e[Oi]=t;return}var h=i.indexOf(t);if(h===-1)return;u<=h&&(a=u)}if(s=i[a]||e.target,s!==t){xe(e,"currentTarget",{configurable:!0,get(){return s||n}});var c=C,d=N;ke(null),Ce(null);try{for(var p,w=[];s!==null&&s!==t;){try{var m=s[Oi]?.[o];m!=null&&(!s.disabled||e.target===s)&&m.call(s,e)}catch(_){p?w.push(_):p=_}if(e.cancelBubble){r||(e[Ps]=t);break}a++,s=a<i.length?i[a]:null}if(p){for(let _ of w)queueMicrotask(()=>{throw _});throw p}}finally{s=null,e[Oi]=t,delete e.currentTarget,ke(c),Ce(d)}}}}var Rm=globalThis?.window?.trustedTypes&&globalThis.window.trustedTypes.createPolicy("svelte-trusted-html",{createHTML:e=>e});var Tu=Jo?"template":"TEMPLATE";function wt(e,t){var r=N;r.nodes===null&&(r.nodes={start:e,end:t,a:null,t:null})}function Gf(e,t){var r=Dt();for(var n of e){if(typeof n=="string"){se(r,Cs(n));continue}if(n===void 0||n[0][0]==="/"){se(r,Mo(n?n[0].slice(3):""));continue}let[a,f,...u]=n,h=a==="svg"?$n:a==="math"?ei:t;var o=ar(a,h,f?.is);for(var i in f)zr(o,i,f[i]);if(u.length>0){var s=dn(o)===Tu?o.content:o;se(s,Gf(u,dn(o)==="foreignObject"?void 0:h))}se(r,o)}return r}function K(e,t){var r=(t&1)!==0;let n=(t&4)!==0?$n:(t&8)!==0?ei:void 0;var o;function i(){var s=Gf(e,n);return r?s:Pe(s)}return()=>{if(A)return wt(O,null),O;var s;if(b!==null?s=i():(o??(o=i()),s=gf(o,!0)),r){var a=Pe(s),f=pn(s);wt(a,f)}else wt(s,s);return s}}function jn(e=""){if(!A){var t=Cs(e+"");return wt(t,t),t}var r=O;return ye(r)!==Dr?(Ue(r,r=Hn()),Z(r)):Io(r),wt(r,r),r}function hn(){if(A)return wt(O,null),O;var e=Dt(),t=Mo(""),r=et();return se(e,t),se(e,r),wt(t,r),e}function V(e,t){if(A){var r=N;((r.f&32768)===0||r.nodes.end===null)&&(r.nodes.end=O),We();return}e!==null&&Ue(e,t)}var ku=589824,jf=!1;var Mt,Lo,jt,gn,Oe,Tt,St,kt,Xr,Wn,Kn,J,Wf,Kf,Hs,Kr,Xf,qs,Mi,Us,Ii=class{constructor(t,r,n,o){B(this,J);P(this,"parent");P(this,"is_pending",!1);P(this,"transform_error");B(this,Mt);B(this,Lo,A?O:null);B(this,jt);B(this,gn);B(this,Oe);B(this,Tt,null);B(this,St,null);B(this,kt,null);B(this,Xr,null);P(this,"local_pending_count",0);B(this,Wn,!1);B(this,Kn,[]);P(this,"effect_pending",null);P(this,"effect_pending_subscriber",null);Y(this,Mt,t),Y(this,jt,r),Y(this,gn,i=>{var s=N;s.b=this,s.f|=128,n(i)}),this.parent=N.b,this.transform_error=o??this.parent?.transform_error??(i=>i),Y(this,Oe,st(()=>{if(A){let i=nn(l(this,Lo));We();let s=D&&i==="[!";if(i.startsWith("[?")){let f=JSON.parse(i.slice("[?".length));T(this,J,Kf).call(this,f)}else s?T(this,J,Xf).call(this):T(this,J,Wf).call(this)}else T(this,J,qs).call(this);if(D&&r.pending)return()=>{Br.delete(this)}},ku)),A&&Y(this,Mt,O)}defer_effect(t){l(this,Kn).push(t)}is_ready(t){return t.is_boundary_ready(l(this,Tt))}reveal(){if(this.is_pending=!1,D&&Br.delete(this),l(this,St)&&Sr(l(this,St),()=>{Y(this,St,null)}),l(this,Xr)){var t=G?De(l(this,Oe).r):null;try{Ue(l(this,Mt),l(this,Xr)),Y(this,Xr,null)}finally{G&&Me(t)}}}queue_effects(t){for(let r of l(this,Kn))ue(r,2048),t.push(r);l(this,Kn).length=0}update_effect_pending(t){D&&(this.local_pending_count+=t,!(!this.effect_pending||l(this,Wn))&&(Y(this,Wn,!0),Ye(()=>{Y(this,Wn,!1),this.effect_pending&&qr(this.effect_pending,this.local_pending_count)})))}error(t){if(t===yt||!jf||!l(this,jt).onerror&&!l(this,jt).failed)throw t;D&&R?.is_fork?(l(this,Tt)&&R.skip_effect(l(this,Tt)),l(this,St)&&R.skip_effect(l(this,St)),l(this,kt)&&R.skip_effect(l(this,kt)),R.oncommit(()=>{T(this,J,Kr).call(this)||T(this,J,Us).call(this,t)})):T(this,J,Us).call(this,t)}};Mt=new WeakMap,Lo=new WeakMap,jt=new WeakMap,gn=new WeakMap,Oe=new WeakMap,Tt=new WeakMap,St=new WeakMap,kt=new WeakMap,Xr=new WeakMap,Wn=new WeakMap,Kn=new WeakMap,J=new WeakSet,Wf=function(){var t=A;try{Y(this,Tt,me(()=>l(this,gn).call(this,l(this,Mt))))}catch(r){t&&le(!0),this.error(r)}},Kf=function(t){let r=l(this,jt).failed,{reset:n,invoke_onerror:o}=T(this,J,Hs).call(this,t);Ye(o),r&&Y(this,kt,me(()=>{r(l(this,Mt),()=>t,()=>n)}))},Hs=function(t){var r=!1,n=!1;let o=()=>{if(!T(this,J,Kr).call(this)){if(r){ya();return}r=!0,n&&Ma(),l(this,kt)!==null&&Sr(l(this,kt),()=>{Y(this,kt,null)}),T(this,J,Mi).call(this,()=>{T(this,J,qs).call(this)})}};return{reset:o,invoke_onerror:()=>{if(!T(this,J,Kr).call(this))try{n=!0,l(this,jt).onerror?.(t,o),n=!1}catch(s){ot(s,l(this,Oe)&&l(this,Oe).parent)}}}},Kr=function(){return(l(this,Oe).f&33570816)!==0},Xf=function(){let t=l(this,jt).pending;!D||!t||(this.is_pending=!0,Y(this,St,me(()=>t(l(this,Mt)))),Ye(()=>{if(!T(this,J,Kr).call(this)){var r=G?De(l(this,Oe).r):null,n=Y(this,Xr,Dt()),o=et();se(n,o);try{Y(this,Tt,T(this,J,Mi).call(this,()=>me(()=>l(this,gn).call(this,o))));var i=Qe.ensure();!D||this.is_ready(i)?this.reveal():Br.add(this)}catch(s){try{this.error(s)}catch(a){ot(a,l(this,Oe).parent)}}finally{G&&Me(r)}}}))},qs=function(){try{this.local_pending_count=0,Y(this,Tt,me(()=>{l(this,gn).call(this,l(this,Mt))}));let n=D?l(this,jt).pending:void 0;var t=Qe.ensure();if(n&&!this.is_ready(t)){this.is_pending=!0;var r=Y(this,Xr,Dt());zn(l(this,Tt),r),Y(this,St,me(()=>n(l(this,Mt)))),Br.add(this)}}catch(n){this.error(n)}},Mi=function(t){var r=N,n=C,o=W;Ce(l(this,Oe)),ke(l(this,Oe)),mr(l(this,Oe).ctx);var i=G?De(l(this,Oe).r):null;try{return Qe.ensure(),t()}finally{Ce(r),ke(n),mr(o),G&&Me(i)}},Us=function(t){if(!jf)return;D&&this.is_pending&&(this.is_pending=!1,Br.delete(this)),l(this,Tt)&&(we(l(this,Tt)),Y(this,Tt,null)),l(this,St)&&(we(l(this,St)),Y(this,St,null)),l(this,kt)&&(we(l(this,kt)),Y(this,kt,null)),A&&(Z(l(this,Lo)),kn(),Z(er()));let r=l(this,jt).failed,n=o=>{if(T(this,J,Kr).call(this))return;let{reset:i,invoke_onerror:s}=T(this,J,Hs).call(this,o);s(),r&&!T(this,J,Kr).call(this)&&Y(this,kt,T(this,J,Mi).call(this,()=>{try{return me(()=>{var a=N;a.b=this,a.f|=128,r(l(this,Mt),()=>o,()=>i)})}catch(a){return ot(a,l(this,Oe).parent),null}}))};Ye(()=>{if(!T(this,J,Kr).call(this)){var o;try{o=this.transform_error(t)}catch(i){ot(i,l(this,Oe)&&l(this,Oe).parent);return}o!==null&&typeof o=="object"&&typeof o.then=="function"?o.then(n,i=>ot(i,l(this,Oe)&&l(this,Oe).parent)):n(o)}})};var zs=!0;function z(e,t){var n;var r=t==null?"":typeof t=="object"?"".concat(t):t;r!==(e[n=so]??(e[n]=nt(e)))&&(e[so]=r,hf(e,"".concat(r)))}function kr(e,t){return Jf(e,t)}function js(e,t){t.intro=t.intro??!1;let r=t.target,n=A,o=O;try{for(var i=Pe(r);i&&(ye(i)!==rt||nt(i)!=="[");)i=$e(i);if(!i)throw yt;le(!0),Z(i);let s=Jf(e,{...t,anchor:i});return D&&R!==null&&R.commit_writes(),le(!1),s}catch(s){if(s instanceof Error&&s.message.split("\n").some(a=>a.startsWith("https://svelte.dev/e/")))throw s;return s!==yt&&console.warn("Failed to hydrate: ",s),t.recover===!1&&Aa(),Oo(r),le(!1),kr(e,t)}finally{le(n),Z(o)}}function Jf(e,t){if(G&&t.renderer){var r=De(t.renderer);try{return Zf(e,t)}finally{Me(r)}}return Zf(e,t)}function Zf(e,{target:t,anchor:r,props:n={},events:o,context:i,intro:s=!0,transformError:a,renderer:f}){var u=void 0,h=Ef(()=>{var c=r??se(t,et());new Ii(c,{pending:()=>{}},p=>{bt({});var w=W;if(i&&(w.c=i),o&&(n.$$events=o),A&&wt(p,null),zs=s,u=e(p,n)||ai(),zs=!0,A&&(N.nodes.end=O,O===null||ye(O)!==rt||nt(O)!=="]"))throw rn(),yt;Et()},a);var d=f?null:Vs(t);return()=>{if(d?.(),c!==r){var p=qn(c);p&&Os(p,c)}}});return Gs.set(u,h),u}var Gs=new WeakMap;function Ws(e,t){let r=Gs.get(e);return r?(Gs.delete(e),r(t)):(g&&xa(),Promise.resolve())}var lr,Wt,Kt,wn,Fo,Po,Bo,Yo,Ar=class{constructor(t,r=!0){P(this,"anchor");B(this,lr,new Map);B(this,Wt,new Map);B(this,Kt,new Map);B(this,wn,new Set);B(this,Fo,!0);B(this,Po,null);B(this,Bo,t=>{if(l(this,lr).has(t)){var r=G?De(l(this,Po)):null;try{var n=l(this,lr).get(t),o=l(this,Wt).get(n);if(o)Un(o),l(this,wn).delete(n);else{var i=l(this,Kt).get(n);i&&(Un(i.effect),l(this,Wt).set(n,i.effect),l(this,Kt).delete(n),g&&(pn(i.fragment)[Qi]=this.anchor),vr(pn(i.fragment)),Ue(this.anchor,i.fragment),o=i.effect,o.f&=-33554433)}l(this,Yo).call(this,t);for(let[s,a]of l(this,Wt)){if(s===n||l(this,wn).has(s))continue;let f=()=>{if(Array.from(l(this,lr).values()).includes(s)){var h=Dt();zn(a,h),se(h,et()),l(this,Kt).set(s,{effect:a,fragment:h})}else we(a);l(this,wn).delete(s),l(this,Wt).delete(s)};l(this,Fo)||!o?(l(this,wn).add(s),Sr(a,f,!1)):f()}}finally{G&&Me(r)}}});B(this,Yo,t=>{for(let n of l(this,lr).keys())(n===t||!n.linked)&&l(this,lr).delete(n);let r=Array.from(l(this,lr).values());for(let[n,o]of l(this,Kt))r.includes(n)||(we(o.effect),l(this,Kt).delete(n))});this.anchor=t,Y(this,Fo,r),Y(this,Po,b)}ensure(t,r){var n=R,o=Do();if(r&&!l(this,Wt).has(t)&&!l(this,Kt).has(t))if(o){var i=Dt(),s=et();se(i,s);var a=me(()=>r(s));a.f|=33554432,n.unskip_new_effect(a),l(this,Kt).set(t,{effect:a,fragment:i})}else l(this,Wt).set(t,me(()=>r(this.anchor)));if(l(this,lr).set(n,t),o){for(let[u,h]of l(this,Wt))u===t?n.unskip_effect(h):n.skip_effect(h);for(let[u,h]of l(this,Kt))u===t?n.unskip_effect(h.effect):n.skip_effect(h.effect);n.oncommit(l(this,Bo)),n.ondiscard(l(this,Yo))}else if(A&&(this.anchor=O),l(this,Bo).call(this,n),!D&&n!==null&&n.has_skipped_branches){var f=l(this,Wt).get(t);f!==void 0&&n.unskip_effect(f)}}};lr=new WeakMap,Wt=new WeakMap,Kt=new WeakMap,wn=new WeakMap,Fo=new WeakMap,Po=new WeakMap,Bo=new WeakMap,Yo=new WeakMap;function ze(e,t,r=!1){var n;A&&(n=O,We());var o=new Ar(e),i=r?65536:0;function s(a,f){if(A){var u=nn(n);if(a!==parseInt(u.substring(1))){var h=er();Z(h),o.anchor=h,le(!1),o.ensure(a,f),le(!0);return}}o.ensure(a,f)}st(()=>{var a=!1;t((f,u=0)=>{a=!0,s(u,f)}),a||s(-1,null)},i)}function Qf(e){var t,r,n="";if(typeof e=="string"||typeof e=="number")n+=e;else if(typeof e=="object")if(Array.isArray(e)){var o=e.length;for(t=0;t<o;t++)e[t]&&(r=Qf(e[t]))&&(n&&(n+=" "),n+=r)}else for(r in e)e[r]&&(n&&(n+=" "),n+=r);return n}function el(){for(var e,t,r=0,n="",o=arguments.length;r<o;r++)(e=arguments[r])&&(t=Qf(e))&&(n&&(n+=" "),n+=t);return n}function Li(e){return typeof e=="object"?el(e):e??""}var tl=[..." 	\n\r\f\xA0\v\uFEFF"];function rl(e,t,r){var n=e==null?"":""+e;if(t&&(n=n?n+" "+t:t),r){for(var o of Object.keys(r))if(r[o])n=n?n+" "+o:o;else if(n.length)for(var i=o.length,s=0;(s=n.indexOf(o,s))>=0;){var a=s+i;(s===0||tl.includes(n[s-1]))&&(a===n.length||tl.includes(n[a]))?n=(s===0?"":n.substring(0,s))+n.substring(a+1):s=a}}return n===""?null:n}function Nr(e,t){return t}function Bu(e,t,r){for(var n=[],o=t.length,i,s=0;s<o;s++){let h=t[s];Sr(h,()=>{if(i){if(i.pending.delete(h),i.done.add(h),i.pending.size===0){var c=e.outrogroups;Ks(e,bn(i.done)),c.delete(i),c.size===0&&(e.outrogroups=null)}}else n.push(h)},!1)}if(n.length===o){var a=r!==null&&e.pending.size===0;if(a){var f=r,u=qn(f);Oo(u),se(u,f),e.items.clear()}Ks(e,t,!a)}else{i={pending:new Set(t),done:new Set(n)};for(let h of n)i.pending.delete(h);(e.outrogroups??(e.outrogroups=new Set)).add(i)}}function al(e){var t=new Set;for(let r of e.pending.values())for(let n of r)t.add(e.items.get(n).e);return t}function Ks(e,t,r=!0){for(var n=e.pending.size>0?al(e):void 0,o=0;o<t.length;o++){var i=t[o];if(n?.has(i)){i.f|=33554432;let s=Dt();zn(i,s),i!==e.effect.last&&(Xt(e,i.prev,i.next),Xt(e,e.effect.last,i),Xt(e,i,null))}else we(t[o],r)}}function Yu(e,t){if(e.outrogroups!==null){for(let r of e.outrogroups)if(r.pending.has(t)||r.done.has(t))return!0}return!1}var nl=new WeakMap,ol={};function il(){var e=nl.get(b??ol);if(e)return e;var t=et();if(b){var r=Dt();se(r,t)}return nl.set(b??ol,t),t}function Zt(e,t,r,n,o,i=null){var s=e,a=new Map,f=(t&4)!==0,u=b;if(f){var h=e;s=A?Z(Pe(h)):se(h,et())}A&&We();var c=null,d=an(()=>{var x=r();return cr(x)?x:x==null?[]:bn(x)});g&&Ct(d,"{#each ...}");var p=new Map,w=!0;function m(x){if((S.effect.f&16384)===0){var $=G?De(u):null;try{S.pending.delete(x);var M=v(d);S.fallback=c,Vu(S,M,s,t,n),c!==null&&(M.length===0?(c.f&33554432)===0?Un(c):(c.f^=33554432,Ho(c,null,s)):Sr(c,()=>{c=null}))}finally{G&&Me($)}y()}}function _(x){S.pending.delete(x),(S.effect.f&16384)===0&&y()}function y(){for(var x,$=S.effect.last;$!==null;){var M=$.prev;if(($.f&32)!==0&&$!==c){if(($.f&33554432)===0)break;x??(x=al(S)),!x.has($)&&!Yu(S,$)&&we($)}$=M}}var E=st(()=>{var x=v(d),$=x.length;let M=!1;if(A){var ne=nn(s)==="[!";ne!==($===0)&&(s=er(),Z(s),le(!1),M=!0)}for(var de=new Set,Q=R,pe=Do(),te=0;te<$;te+=1){A&&ye(O)===rt&&nt(O)==="]"&&(s=O,M=!0,le(!1));var q=x[te],re=n(q,te);if(g){var Jt=n(q,te);re!==Jt&&Sa(String(te),String(re),String(Jt))}var Ee=w?null:a.get(re);Ee?(Ee.v&&qr(Ee.v,q),Ee.i&&qr(Ee.i,te),pe&&Q.unskip_effect(Ee.e)):(Ee=Hu(a,w?s:il(),q,re,te,o,t,r),w||(Ee.e.f|=33554432,pe&&Q.unskip_new_effect(Ee.e)),a.set(re,Ee)),de.add(re)}if($===0&&i&&!c&&(w?c=me(()=>i(s)):(c=me(()=>i(il())),c.f|=33554432,pe&&Q.unskip_new_effect(c))),pe&&c!==null&&($===0?Q.unskip_effect(c):Q.skip_effect(c)),$>de.size&&(g?qu(x,n):es("","","")),A&&$>0&&Z(er()),!w){if(p.set(Q,de),pe){for(let[Lt,Jr]of a)de.has(Lt)||Q.skip_effect(Jr.e);Q.oncommit(m),Q.ondiscard(_)}else if(m(Q),!D&&Q!==null&&Q.has_skipped_branches){for(let Lt of de){var Nt=a.get(Lt);Nt!==void 0&&Q.unskip_effect(Nt.e)}$===0&&c!==null&&Q.unskip_effect(c)}}M&&le(!0),v(d)}),S={effect:E,flags:t,items:a,pending:p,outrogroups:null,fallback:c};w=!1,A&&(s=O)}function Vo(e){for(;e!==null&&(e.f&32)===0;)e=e.next;return e}function Vu(e,t,r,n,o){var i=(n&8)!==0,s=t.length,a=e.items,f=Vo(e.effect.first),u,h=null,c,d=[],p=[],w,m,_,y;if(i)for(y=0;y<s;y+=1)w=t[y],m=o(w,y),_=a.get(m).e,(_.f&33554432)===0&&(_.nodes?.a?.measure(),(c??(c=new Set)).add(_));for(y=0;y<s;y+=1){if(w=t[y],m=o(w,y),_=a.get(m).e,e.outrogroups!==null)for(let te of e.outrogroups)te.pending.delete(_),te.done.delete(_);if((_.f&8192)!==0&&(Un(_),i&&(_.nodes?.a?.unfix(),(c??(c=new Set)).delete(_))),(_.f&33554432)!==0)if(_.f^=33554432,_===f)Ho(_,null,r);else{var E=h?h.next:f;_===e.effect.last&&(e.effect.last=_.prev),_.prev&&(_.prev.next=_.next),_.next&&(_.next.prev=_.prev),Xt(e,h,_),Xt(e,_,E),Ho(_,E,r),h=_,d=[],p=[],f=Vo(h.next);continue}if(_!==f){if(u!==void 0&&u.has(_)){if(d.length<p.length){var S=p[0],x;h=S.prev;var $=d[0],M=d[d.length-1];for(x=0;x<d.length;x+=1)Ho(d[x],S,r);for(x=0;x<p.length;x+=1)u.delete(p[x]);Xt(e,$.prev,M.next),Xt(e,h,$),Xt(e,M,S),f=S,h=M,y-=1,d=[],p=[]}else u.delete(_),Ho(_,f,r),Xt(e,_.prev,_.next),Xt(e,_,h===null?e.effect.first:h.next),Xt(e,h,_),h=_;continue}for(d=[],p=[];f!==null&&f!==_;)(u??(u=new Set)).add(f),p.push(f),f=Vo(f.next);if(f===null)continue}(_.f&33554432)===0&&d.push(_),h=_,f=Vo(_.next)}if(e.outrogroups!==null){for(let te of e.outrogroups)te.pending.size===0&&(Ks(e,bn(te.done)),e.outrogroups?.delete(te));e.outrogroups.size===0&&(e.outrogroups=null)}if(f!==null||u!==void 0){var ne=[];if(u!==void 0)for(_ of u)(_.f&8192)===0&&ne.push(_);for(;f!==null;)(f.f&8192)===0&&f!==e.fallback&&ne.push(f),f=Vo(f.next);var de=ne.length;if(de>0){var Q=(n&4)!==0&&s===0?r:null;if(i){for(y=0;y<de;y+=1){var pe=ne[y].nodes?.a;pe?.measure(),pe?.capture_size()}for(y=0;y<de;y+=1)ne[y].nodes?.a?.set_position();for(y=0;y<de;y+=1)ne[y].nodes?.a?.set_transform()}Bu(e,ne,Q)}}i&&Ye(()=>{if(c!==void 0)for(_ of c)_.nodes?.a?.apply()})}function Hu(e,t,r,n,o,i,s,a){var f=(s&1)!==0?(s&16)===0?Hr(r,!1,!1):ht(r):null,u=(s&2)!==0?ht(o):null;return g&&f&&(f.trace=()=>{a()[u?.v??o]}),{v:f,i:u,e:me(()=>(i(t,f??r,u??o,a),()=>{e.delete(n)}))}}function Ho(e,t,r){if(e.nodes)for(var n=e.nodes.start,o=e.nodes.end,i=t&&(t.f&33554432)===0?t.nodes.start:r;n!==null;){var s=$e(n);if(Ue(i,n),n===o)return;n=s}}function Xt(e,t,r){t===null?e.effect.first=r:t.next=r,r===null?e.effect.last=t:r.prev=t}function qu(e,t){let r=new Map,n=e.length;for(let o=0;o<n;o++){let i=t(e[o],o);if(r.has(i)){let s=String(r.get(i)),a=String(o),f=String(i);f.startsWith("[object ")&&(f=null),es(s,a,f)}r.set(i,o)}}function At(e,t,r,n,o,i){var s=e[io];if(A||s!==r||s===void 0||G&&b!==null){var a=rl(r,n,i);(!A||a!==Gr(e,"class"))&&(a==null?jr(e,"class"):t?e.className=a:zr(e,"class",a)),e[io]=r}else if(i&&o!==i)for(var f in i){var u=!!i[f];(o==null||u!==!!o[f])&&wf(e,f,u)}return i}var fc=Symbol("is custom element"),lc=Symbol("is html"),uc=Jo?"link":"LINK";function Js(e,t,r,n){var o=cc(e);if(A&&(o[t]=Gr(e,t),t==="src"||t==="srcset"||t==="href"&&dn(e)===uc)){n||pc(e,t,r??"");return}var i=o[t];i!==(o[t]=r)&&(r==null?jr(e,t):typeof r!="string"&&dc(e).has(t)?e[t]=r:A&&(typeof r=="number"||typeof r=="boolean")&&i===String(r)||zr(e,t,r))}function cc(e){var t;return e[t=Zo]??(e[t]={[fc]:dn(e).includes("-"),[lc]:b==null&&e.namespaceURI===fo})}var ll=new Map,_c=new Set;function dc(e){if(b)return _c;var t=Gr(e,"is"),r=t||dn(e),n=ll.get(r);if(n)return n;n=new Set,(!customElements||!(t||r.includes("-"))||customElements.get(t||r.toLowerCase()))&&ll.set(r,n);for(var o,i=e,s=Element.prototype;s!==i;){o=Wi(i);for(var a in o)o[a].set&&a!=="innerHTML"&&a!=="textContent"&&a!=="innerText"&&n.add(a);i=tn(i)}return n}function pc(e,t,r){!g||b!=null||t==="srcset"&&vc(e,r)||Zs(Gr(e,t)??"",r)||wa(t,e.outerHTML.replace(e.innerHTML,e.innerHTML&&"..."),String(r))}function Zs(e,t){return e===t||b!=null?!0:new URL(e,document.baseURI).href===new URL(t,document.baseURI).href}function ul(e){return e.split(",").map(t=>t.trim().split(" ").filter(Boolean))}function vc(e,t){if(b!=null)return!0;var r=ul(e.srcset),n=ul(t);return n.length===r.length&&n.every(([o,i],s)=>i===r[s][1]&&(Zs(r[s][0],o)||Zs(o,r[s][0])))}function Pi(e,t,r){if(e==null)return t(void 0),r&&r(void 0),je;let n=ae(()=>e.subscribe(t,r));return n.unsubscribe?()=>n.unsubscribe():n}var Xn=[];function Bi(e,t=je){let r=null,n=new Set;function o(a){if(oi(e,a)&&(e=a,r)){let f=!Xn.length;for(let u of n)u[1](),Xn.push(u,e);if(f){for(let u=0;u<Xn.length;u+=2)Xn[u][0](Xn[u+1]);Xn.length=0}}}function i(a){o(a(e))}function s(a,f=je){let u=[a,f];return n.add(u),n.size===1&&(r=t(o,i)||je),a(e),()=>{n.delete(u),n.size===0&&r&&(r(),r=null)}}return{set:o,update:i,subscribe:s}}function Yi(e){let t;return Pi(e,r=>t=r)(),t}var Vi=!1,ea=Symbol("unmounted");function Rr(e,t,r){let n=r[t]??(r[t]={store:null,source:Hr(void 0),unsubscribe:je});if(g&&(n.source.label=t),n.store!==e&&!(ea in r))if(n.unsubscribe(),n.store=e??null,e==null)n.source.v=void 0,n.unsubscribe=je;else{var o=!0;n.unsubscribe=Pi(e,i=>{o?n.source.v=i:Er(n.source,i)}),o=!1}return e&&ea in r?Yi(e):v(n.source)}function Cr(){let e={};function t(){Le(()=>{for(var r in e)e[r].unsubscribe();xe(e,ea,{enumerable:!1,value:!0})})}return[e,t]}function ta(e){var t=Vi;try{return Vi=!1,[e(),Vi]}finally{Vi=t}}function ra(e,t,r,n){var o=!Mr||(r&2)!==0,i=(r&8)!==0,s=(r&16)!==0,a=n,f=!0,u=void 0,h=()=>s&&o?(u??(u=Lr(n)),v(u)):(f&&(f=!1,a=s?ae(n):n),a);let c;if(i){var d=vt in e||oo in e;c=Ge(e,t)?.set??(d&&t in e?S=>e[t]=S:void 0)}var p,w=!1;i?[p,w]=ta(()=>e[t]):p=e[t],p===void 0&&n!==void 0&&(p=h(),c&&(o&&Na(t),c(p)));var m;if(o?m=()=>{var S=e[t];return S===void 0?h():(f=!0,S)}:m=()=>{var S=e[t];return S!==void 0&&(a=void 0),S===void 0?a:S},o&&(r&4)===0)return m;if(c){var _=e.$$legacy;return(function(S,x){return arguments.length>0?((!o||!x||_||w)&&c(x?m():S),S):m()})}var y=((r&1)!==0?Lr:an)(m);g&&(y.label=t),i&&v(y);var E=N;return(function(S,x){if(arguments.length>0){let $=x?v(y):o&&i?ir(S):S;return Er(y,$),a!==void 0&&(a=$),S}return(E.f&16384)!==0?y.v:v(y)})}function pl(e){return new na(e)}var Or,It,na=class{constructor(t){B(this,Or);B(this,It);var r=new Map,n=(s,a)=>{var f=Hr(a,!1,!1);return r.set(s,f),f};let o=new Proxy({...t.props||{},$$events:{}},{get(s,a){return v(r.get(a)??n(a,Reflect.get(s,a)))},has(s,a){return a===oo?!0:(v(r.get(a)??n(a,Reflect.get(s,a))),Reflect.has(s,a))},set(s,a,f){return Er(r.get(a)??n(a,f),f),Reflect.set(s,a,f)}}),i={target:t.target,anchor:t.anchor,props:o,context:t.context,intro:t.intro??!1,recover:t.recover,transformError:t.transformError};Y(this,It,t.hydrate?js(t.component,i):kr(t.component,i)),!D&&(!t?.props?.$$host||t.sync===!1)&&Pn(),Y(this,Or,o.$$events);for(let s of Object.keys(l(this,It)))s==="$set"||s==="$destroy"||s==="$on"||xe(this,s,{get(){return l(this,It)[s]},set(a){l(this,It)[s]=a},enumerable:!0});l(this,It).$set=s=>{Object.assign(o,s)},l(this,It).$destroy=()=>{Ws(l(this,It))}}$set(t){l(this,It).$set(t)}$on(t,r){l(this,Or)[t]=l(this,Or)[t]||[];let n=(...o)=>r.call(this,...o);return l(this,Or)[t].push(n),()=>{l(this,Or)[t]=l(this,Or)[t].filter(o=>o!==n)}}$destroy(){l(this,It).$destroy()}};Or=new WeakMap,It=new WeakMap;var Nc;typeof HTMLElement=="function"&&(Nc=class extends HTMLElement{constructor(t,r,n){super();P(this,"$$ctor");P(this,"$$s");P(this,"$$c");P(this,"$$cn",!1);P(this,"$$d",{});P(this,"$$r",!1);P(this,"$$p_d",{});P(this,"$$l",{});P(this,"$$l_u",new Map);P(this,"$$me");P(this,"$$shadowRoot",null);this.$$ctor=t,this.$$s=r,n&&(this.$$shadowRoot=this.attachShadow(n))}addEventListener(t,r,n){if(this.$$l[t]=this.$$l[t]||[],this.$$l[t].push(r),this.$$c){let o=this.$$c.$on(t,r);this.$$l_u.set(r,o)}super.addEventListener(t,r,n)}removeEventListener(t,r,n){if(super.removeEventListener(t,r,n),this.$$c){let o=this.$$l_u.get(r);o&&(o(),this.$$l_u.delete(r))}}async connectedCallback(){if(this.$$cn=!0,!this.$$c){let t=function(o){return i=>{let s=ar("slot");o!=="default"&&(s.name=o),V(i,s)}};if(await Promise.resolve(),!this.$$cn||this.$$c)return;let r={},n=Rc(this);for(let o of this.$$s)o in n&&(o==="default"&&!this.$$d.children?(this.$$d.children=t(o),r.default=!0):r[o]=t(o));for(let o of this.attributes){let i=this.$$g_p(o.name);i in this.$$d||(this.$$d[i]=oa(i,o.value,this.$$p_d,"toProp"))}for(let o in this.$$p_d)!(o in this.$$d)&&this[o]!==void 0&&(this.$$d[o]=this[o],delete this[o]);this.$$c=pl({component:this.$$ctor,target:this.$$shadowRoot||this,props:{...this.$$d,$$slots:r,$$host:this}}),this.$$me=Ri(()=>{pt(()=>{this.$$r=!0;for(let o of ji(this.$$c)){if(!this.$$p_d[o]?.reflect)continue;this.$$d[o]=this.$$c[o];let i=oa(o,this.$$d[o],this.$$p_d,"toAttribute");i==null?this.removeAttribute(this.$$p_d[o].attribute||o):this.setAttribute(this.$$p_d[o].attribute||o,i)}this.$$r=!1})});for(let o in this.$$l)for(let i of this.$$l[o]){let s=this.$$c.$on(o,i);this.$$l_u.set(i,s)}this.$$l={}}}attributeChangedCallback(t,r,n){this.$$r||(t=this.$$g_p(t),this.$$d[t]=oa(t,n,this.$$p_d,"toProp"),this.$$c?.$set({[t]:this.$$d[t]}))}disconnectedCallback(){this.$$cn=!1,Promise.resolve().then(()=>{!this.$$cn&&this.$$c&&(this.$$c.$destroy(),this.$$me(),this.$$c=void 0)})}$$g_p(t){return ji(this.$$p_d).find(r=>this.$$p_d[r].attribute===t||!this.$$p_d[r].attribute&&r.toLowerCase()===t)||t}});function oa(e,t,r,n){let o=r[e]?.type;if(t=o==="Boolean"&&typeof t!="boolean"?t!=null:t,!n||!r[e])return t;if(n==="toAttribute")switch(o){case"Object":case"Array":return t==null?null:JSON.stringify(t);case"Boolean":return t?"":null;case"Number":return t??null;default:return t}else switch(o){case"Object":case"Array":return t&&JSON.parse(t);case"Boolean":return t;case"Number":return t!=null?+t:t;default:return t}}function Rc(e){let t={};return e.childNodes.forEach(r=>{t[r.slot||"default"]=!0}),t}if(g){let e=function(t){if(!(t in globalThis)){let r;Object.defineProperty(globalThis,t,{configurable:!0,get:()=>{if(r!==void 0)return r;Ra(t)},set:n=>{r=n}})}};e("$state"),e("$effect"),e("$derived"),e("$inspect"),e("$props"),e("$bindable")}mf();var vl;typeof window<"u"&&((vl=globalThis.__svelte??(globalThis.__svelte={})).v??(vl.v=new Set)).add("5");var _e=e=>typeof e=="number"&&Number.isFinite(e),tt=e=>_e(e)?new Date(e*1e3).toLocaleString("zh-CN",{hour12:!1,timeZoneName:"short"}):"\u672A\u77E5",xn=e=>_e(e)&&e>=0?(e*1e3).toFixed(1)+" ms":"",Hi=e=>e==="system"?"\u7CFB\u7EDF\u9ED8\u8BA4\u8DEF\u5F84":e==="proxy"?"\u663E\u5F0F\u4EE3\u7406\u8DEF\u5F84":e==="local"?"\u672C\u5730\u88AB\u52A8\u89C2\u6D4B":"\u672A\u77E5\u8DEF\u5F84";function Zr(e){if(!_e(e)||e<0)return"\u672A\u77E5";let t=Math.floor(e);return t<60?t+" \u79D2":t<3600?Math.floor(t/60)+" \u5206 "+t%60+" \u79D2":Math.floor(t/3600)+" \u5C0F\u65F6 "+Math.floor(t%3600/60)+" \u5206"}var Zn=e=>e==="success"?"ok":e==="failure"?"fail":"unknown";var Oc=K([["circle",{cx:"7",cy:"7",r:"4.4"}],["path",{d:"M7 4.3V7.1L9.1 8.3"}]],5),Dc=K([["path",{d:"M3.2 7.3 5.7 9.8 10.8 4.2"}]],4),Mc=K([["path",{d:"M4 4 10 10M10 4 4 10"}]],4),Ic=K([["path",{d:"M5.2 5.5a1.9 1.9 0 1 1 3.1 1.5c-.6.4-1.1.8-1.1 1.6"}],["circle",{cx:"7.2",cy:"10",r:".5"}]],5),Lc=K([["span",null,["svg",{class:"status-icon",viewBox:"0 0 14 14",width:"14",height:"14","aria-hidden":"true",fill:"none",stroke:"currentColor","stroke-width":"1.6","stroke-linecap":"round","stroke-linejoin":"round"},,]," ",,]]);function Jn(e,t){bt(t,!0);let r=ra(t,"stale",3,!1),n=new Map(Object.entries({success:"\u6210\u529F",failure:"\u5931\u8D25",observed:"\u5DF2\u89C2\u6D4B",unknown:"\u672A\u77E5",skipped:"\u5DF2\u8DF3\u8FC7"})),o=new Map(Object.entries({timeout:"\u8D85\u65F6",synthetic_timeout:"\u6A21\u62DF\u8D85\u65F6",dns_error:"DNS \u89E3\u6790\u9519\u8BEF",connect_error:"\u8FDE\u63A5\u9519\u8BEF",tls_error:"TLS \u9519\u8BEF",tls_verify_error:"TLS \u9A8C\u8BC1\u9519\u8BEF",tool_missing:"\u7F3A\u5C11\u5DE5\u5177"})),i=ge(()=>typeof t.error=="string"&&t.status==="failure"?o.get(t.error):void 0);var s=Lc(),a=j(s),f=j(a);{var u=_=>{var y=Oc();kn(),V(_,y)},h=_=>{var y=Dc();V(_,y)},c=_=>{var y=Mc();V(_,y)},d=_=>{var y=Ic();kn(),V(_,y)};ze(f,_=>{r()?_(u):t.status==="success"?_(h,1):t.status==="failure"?_(c,2):_(d,-1)})}H(a);var p=I(a),w=I(p);{var m=_=>{var y=jn();Ae(()=>z(y,"\xB7 ".concat(v(i)??""))),V(_,y)};ze(w,_=>{v(i)&&_(m)})}H(s),Ae((_,y)=>{At(s,1,"badge ".concat(_??"")),z(p,"".concat(r()&&t.status?"\u5F53\u524D\u672A\u77E5 \xB7 \u5386\u53F2":"").concat(y??""))},[()=>r()?"unknown":Zn(t.status),()=>n.get(t.status??"")??"\u672A\u77E5"]),V(e,s),Et()}var Fc=K([["path",{d:"M6 19a4 4 0 0 1-1-8 7 7 0 0 1 14 0 4 4 0 0 1-1 8ZM12 15V8m-3 3 3-3 3 3"}]],4),Pc=K([["path",{d:"M2 7a17 17 0 0 1 20 0L12 20Z",fill:"currentColor"}]],4),Bc=K([["li",null,["span",{class:"path-probe-id"}," "]," ",," ",["span",{class:"path-probe-ms"}," "]]]),Yc=K([["ul",{class:"path-probes"}]]),Vc=K([["p",{class:"muted"},"\u6682\u65E0\u63A2\u6D4B\u6570\u636E"]]),Hc=K([["article",null,["div",{class:"path-head"},["h2",null,["svg",{class:"tile","aria-hidden":"true",viewBox:"0 0 24 24"},,]," "],,]," ",," ",["details",null,["summary",null," "]," ",["p",null," "]]]]);function ia(e,t){bt(t,!0);let r=()=>Rr(t.view,"$view",n),[n,o]=Cr();var i=hn(),s=sr(i);Zt(s,16,()=>["system","proxy"],Nr,(a,f)=>{let u=ge(()=>r().samples.filter(q=>q.path===f)),h=ge(()=>!r().fresh||!v(u).length||!v(u).every(r().recent)?void 0:v(u).some(q=>q.status==="failure")?"failure":v(u).every(q=>q.status==="success")?"success":void 0);var c=Hc(),d=j(c),p=j(d),w=j(p),m=j(w);{var _=q=>{var re=Fc();V(q,re)},y=q=>{var re=Pc();V(q,re)};ze(m,q=>{f==="system"?q(_):q(y,-1)})}H(w);var E=I(w);H(p);var S=I(p);{let q=ge(()=>v(h)==="failure"&&v(u).length===1?v(u)[0].error:void 0),re=ge(()=>!r().fresh&&v(u).length>0);Jn(S,{get status(){return v(h)},get error(){return v(q)},get stale(){return v(re)}})}H(d);var x=I(d,2);{var $=q=>{var re=Yc();Zt(re,21,()=>v(u),Jt=>Jt.id,(Jt,Ee)=>{var Nt=Bc(),Lt=j(Nt),Jr=X(Lt,!0),Qr=I(Lt,2);{var eo=Qt=>{{let ro=ge(()=>!r().recent(v(Ee)));Jn(Qt,{get status(){return v(Ee).status},get error(){return v(Ee).error},get stale(){return v(ro)}})}};ze(Qr,Qt=>{(v(u).length>1||!v(h))&&Qt(eo)})}var yn=I(Qr,2),to=X(yn,!0);H(Nt),Ae(Qt=>{z(Jr,v(Ee).id||"\u672A\u77E5\u63A2\u6D4B"),z(to,Qt)},[()=>xn(v(Ee).timings?.total)||"\u672A\u63D0\u4F9B"]),V(Jt,Nt)}),H(re),V(q,re)},M=q=>{var re=Vc();V(q,re)};ze(x,q=>{v(u).length?q($):q(M,-1)})}var ne=I(x,2),de=j(ne),Q=X(de,!0),pe=I(de,2),te=X(pe);H(ne),H(c),Ae((q,re)=>{At(c,1,"card status-".concat(q??"")),z(E," ".concat(re??"")),z(Q,f==="system"?"\u53EF\u80FD\u7ECF\u8FC7\u4EE3\u7406":"\u4EC5\u6307\u5B9A\u4EE3\u7406\u7AEF\u70B9"),z(te,"".concat(f==="system"?"\u7CFB\u7EDF\u9ED8\u8BA4\u8DEF\u5F84\u53EF\u80FD\u7ECF\u8FC7 TUN\u3001\u51FA\u53E3\u8282\u70B9\u6216\u7CFB\u7EDF\u4EE3\u7406\uFF0C\u4E0D\u4EE3\u8868\u76F4\u8FDE\u3002":"\u6B64\u5904\u53EA\u89C2\u5BDF\u6307\u5B9A\u4EE3\u7406\u7AEF\u70B9\uFF0C\u4E0D\u4EE3\u8868\u5168\u90E8\u7CFB\u7EDF\u6D41\u91CF\u3002","\u6210\u529F\u4EC5\u9650\u672C\u7EC4\u6700\u8FD1\u63A2\u6D4B\uFF0C\u6837\u672C\u8FC7\u671F\u65F6\u5F53\u524D\u72B6\u6001\u672A\u77E5\u3002"))},[()=>Zn(v(h)),()=>Hi(f)]),V(a,c)}),V(e,i),Et(),o()}var qc=K([" ",,],1),Uc=K([["p",null," "]]),zc=K([["details",null,["summary",null,,]," ",,]]),Gc=K([["p",{class:"muted"},"\u5FEB\u7167\u672A\u8BB0\u5F55\u7A7A\u7A97 \xB7 \u5386\u53F2\u8FDE\u7EED\u6027\u672A\u77E5"]]);function sa(e,t){bt(t,!0);let r=()=>Rr(t.view,"$view",n),[n,o]=Cr(),i=d=>d.reason==="collector_restart"?"\u91C7\u96C6\u5668\u91CD\u542F":d.reason==="sleep_or_clock_jump"?"\u4F11\u7720\u6216\u65F6\u949F\u8DF3\u53D8":d.reason||"\u672A\u77E5\u539F\u56E0",s=d=>_e(d.end)&&_e(d.start)?d.end-d.start:null,a=d=>d.reason==="collector_restart"&&(s(d)??0)>=180;var f=hn(),u=sr(f);{var h=d=>{let p=ge(()=>r().gaps[0]);var w=zc(),m=j(w),_=j(m);{var y=x=>{var $=jn();Ae((M,ne)=>z($,"".concat(M??""," \xB7 ").concat(ne??"")),[()=>i(v(p)),()=>Zr(s(v(p)))]),V(x,$)},E=x=>{var $=qc(),M=sr($),ne=I(M);{var de=pe=>{var te=jn("\xB7 \u542B\u91CD\u542F\u7A7A\u7A97 \u2265 3 \u5206\u949F");V(pe,te)},Q=ge(()=>r().gaps.some(a));ze(ne,pe=>{v(Q)&&pe(de)})}Ae(()=>z(M,"".concat(r().gaps.length??""," \u6BB5\u7A7A\u7A97"))),V(x,$)};ze(_,x=>{r().gaps.length===1?x(y):x(E,-1)})}H(m);var S=I(m,2);Zt(S,1,()=>r().gaps,Nr,(x,$)=>{var M=Uc(),ne=X(M);Ae((de,Q,pe,te,q)=>{At(M,1,de),z(ne,"".concat(Q??""," \u2192 ").concat(pe??""," \xB7 ").concat(te??""," \xB7 ").concat(q??""))},[()=>Li(a(v($))?"gap-long":"muted"),()=>tt(v($).start),()=>tt(v($).end),()=>i(v($)),()=>Zr(s(v($)))]),V(x,M)}),H(w),V(d,w)},c=d=>{var p=Gc();V(d,p)};ze(u,d=>{r().gaps.length?d(h):d(c,-1)})}V(e,f),Et(),o()}var jc=K([["p",{class:"scale muted"}," "]]),Wc=K([["svg",{class:"duration","aria-hidden":"true",viewBox:"0 0 100 8",preserveAspectRatio:"none"},["rect",{height:"8"}]]],4),Kc=K([["div",null,["dt",null," "],["dd",null," "]]]),Xc=K([["dl",{class:"timings"}]]),Zc=K([["p",{class:"muted"}," "]]),Jc=K([["article",null,["div",{class:"row-head"},["h2",null," "],,]," ",["div",{class:"probe-reading"},["div",null,["strong",null," "]," ",["span",{class:"source-kind"}," "]," ",["div",{class:"muted"}," "]]," ",," ",["strong",{class:"duration-value"}," "]]," ",," ",," ",["details",{class:"evidence-fold"},["summary",null,"\u539F\u59CB\u8BC1\u636E"],["pre",{class:"evidence"}," "]]]]),Qc=K([["div",{class:"empty"},"\u6682\u65E0\u63A2\u6D4B\u7ED3\u679C \xB7 \u72B6\u6001\u672A\u77E5"]]),e_=K([,," ",,],1);function aa(e,t){bt(t,!0);let r=()=>Rr(t.view,"$view",n),[n,o]=Cr(),i=[["dns","DNS"],["connect","\u8FDE\u63A5"],["tls","TLS"],["first_byte","\u9996\u5B57\u8282"]];function s(m){let _=m.timings?.total;return _e(_)&&_>=0?_:void 0}let a=ge(()=>r().samples.filter(r().recent).map(s).filter(_e)),f=ge(()=>v(a).length>1?Math.max(...v(a)):0);function u(m){let _=x=>x!=null&&x!==!1&&x!=="",y=_(m.interface_observation_error)?"\u63A5\u53E3\u89C2\u6D4B\u6709\u8BEF":Array.isArray(m.interfaces)?"\u63A5\u53E3 ".concat(m.interfaces.length," \u4E2A"):"\u63A5\u53E3\u672A\u77E5",E=_(m.route_observation_error)?"\u8DEF\u7531\u89C2\u6D4B\u6709\u8BEF":Array.isArray(m.ipv4_default_routes)?m.ipv4_default_routes.length?"\u6709 IPv4 \u9ED8\u8BA4\u8DEF\u7531":"\u65E0 IPv4 \u9ED8\u8BA4\u8DEF\u7531":"IPv4 \u9ED8\u8BA4\u8DEF\u7531\u672A\u77E5",S=_(m.service_observation_error)?"\u670D\u52A1\u89C2\u6D4B\u6709\u8BEF":m.services==null?"\u670D\u52A1\u89C2\u6D4B\u672A\u77E5":"\u670D\u52A1\u89C2\u6D4B\u65E0\u62A5\u9519";return[y,E,S].join(" \xB7 ")}function h(m){return JSON.stringify({error:m.error??null,http_status:m.http_status??null,timings_seconds:m.timings||{},...m.type==="passive"?{synthetic:m.synthetic??null,platform:m.platform,interfaces:m.interfaces,interface_states:m.interface_states,interface_observation_error:m.interface_observation_error,route_observation_error:m.route_observation_error,services:m.services,service_observation_error:m.service_observation_error,ipv4_default_routes:m.ipv4_default_routes,route_fingerprint:m.route_fingerprint,macos_readonly:m.macos_readonly??null}:{}},null,2)}var c=e_(),d=sr(c);{var p=m=>{var _=jc(),y=X(_);Ae(E=>z(y,"\u8FD1\u671F\u6837\u672C \xB7 \u540C\u4E00\u523B\u5EA6 0 \u2013 ".concat(E??"")),[()=>xn(v(f))]),V(m,_)};ze(d,m=>{v(f)>0&&m(p)})}var w=I(d,2);Zt(w,1,()=>r().samples,m=>m.id,(m,_)=>{let y=ge(()=>!r().recent(v(_))),E=ge(()=>s(v(_))),S=ge(()=>i.filter(([Be])=>xn(v(_).timings?.[Be])));var x=Jc(),$=j(x),M=j($),ne=X(M,!0),de=I(M);Jn(de,{get status(){return v(_).status},get error(){return v(_).error},get stale(){return v(y)}}),H($);var Q=I($,2),pe=j(Q),te=j(pe),q=X(te,!0),re=I(te,2),Jt=X(re,!0),Ee=I(re,2),Nt=X(Ee,!0);H(pe);var Lt=I(pe,2);{var Jr=Be=>{var xt=Wc(),en=X(xt);Ae(()=>Js(en,"width",v(E)/v(f)*100)),V(Be,xt)};ze(Lt,Be=>{v(f)>0&&!v(y)&&v(E)!==void 0&&Be(Jr)})}var Qr=I(Lt,2),eo=X(Qr);H(Q);var yn=I(Q,2);{var to=Be=>{var xt=Xc();Zt(xt,21,()=>v(S),Nr,(en,no)=>{var zo=ge(()=>Zi(v(no),2));let El=()=>v(zo)[0],$l=()=>v(zo)[1];var zi=Kc(),ua=j(zi),Tl=X(ua,!0),Sl=I(ua),kl=X(Sl,!0);H(zi),Ae(Al=>{z(Tl,$l()),z(kl,Al)},[()=>xn(v(_).timings?.[El()])]),V(en,zi)}),H(xt),V(Be,xt)};ze(yn,Be=>{v(S).length&&Be(to)})}var Qt=I(yn,2);{var ro=Be=>{var xt=Zc(),en=X(xt,!0);Ae(no=>z(en,no),[()=>u(v(_))]),V(Be,xt)};ze(Qt,Be=>{v(_).type==="passive"&&Be(ro)})}var Uo=I(Qt,2),qi=I(j(Uo)),Ui=X(qi,!0);H(Uo),H(x),Ae((Be,xt,en,no,zo)=>{At(x,1,"card status-".concat(Be??"")),z(ne,v(_).id),z(q,xt),z(Jt,v(_).type||"\u672A\u77E5"),z(Nt,en),z(eo,"".concat(v(y)?"\u5386\u53F2":"","\u603B\u8017\u65F6 ").concat(no??"")),z(Ui,zo)},[()=>v(y)?"unknown":Zn(v(_).status),()=>Hi(v(_).path),()=>tt(v(_).observed_at),()=>xn(v(E))||"\u672A\u63D0\u4F9B",()=>h(v(_))]),V(m,x)},m=>{var _=Qc();V(m,_)}),V(e,c),Et(),o()}var t_=K([["article",null,["div",{class:"row-head"},["h2",null," "]," ",["span",null," "]]," ",["dl",{class:"details"},["div",null,["dt",null,"\u9996\u6B21\u5931\u8D25"],["dd",null," "]]," ",["div",null,["dt",null,"\u6062\u590D\u786E\u8BA4"],["dd",null," "]]," ",["div",null,["dt",null,"\u89C2\u6D4B\u533A\u95F4"],["dd",null," "]]]," ",["details",{class:"evidence-fold"},["summary",null,"\u4E8B\u4EF6\u8BC1\u636E \xB7 \u6839\u56E0\u672A\u5224\u5B9A"]," ",["dl",{class:"details"},["div",null,["dt",null,"\u4E0A\u6B21\u6210\u529F"],["dd",null," "]]," ",["div",null,["dt",null,"\u8FDE\u7EED\u5931\u8D25\u8FBE\u5230\u9608\u503C"],["dd",null," "]]," ",["div",null,["dt",null,"\u9996\u6B21\u89C2\u5BDF\u5230\u6062\u590D"],["dd",null," "]]]," ",["p",{class:"muted"}," "]]]]),r_=K([["div",{class:"empty"},"\u5F53\u524D\u5FEB\u7167\u672A\u8BB0\u5F55\u4E8B\u4EF6\uFF1B\u4E0D\u7B49\u540C\u4E8E\u7F51\u7EDC\u4ECE\u672A\u53D1\u751F\u6545\u969C\u3002"]]);function fa(e,t){bt(t,!0);let r=()=>Rr(t.view,"$view",n),[n,o]=Cr();var i=hn(),s=sr(i);Zt(s,1,()=>r().incidents,Nr,(a,f)=>{let u=ge(()=>_e(v(f).recovered_at)&&v(f).end_reason==="recovered"),h=ge(()=>v(u)?"\u5DF2\u89C2\u5BDF\u5230\u6062\u590D":v(f).end_reason==="observation_gap"?"\u76D1\u63A7\u4E2D\u65AD \xB7 \u7ED3\u675F\u672A\u77E5":r().fresh?"\u672A\u8BB0\u5F55\u6062\u590D":"\u5F53\u524D\u672A\u77E5 \xB7 \u672A\u8BB0\u5F55\u6062\u590D");var c=t_(),d=j(c),p=j(d),w=X(p),m=I(p,2),_=X(m,!0);H(d);var y=I(d,2),E=j(y),S=I(j(E)),x=X(S,!0);H(E);var $=I(E,2),M=I(j($)),ne=X(M,!0);H($);var de=I($,2),Q=I(j(de)),pe=X(Q,!0);H(de),H(y);var te=I(y,2),q=I(j(te),2),re=j(q),Jt=I(j(re)),Ee=X(Jt,!0);H(re);var Nt=I(re,2),Lt=I(j(Nt)),Jr=X(Lt,!0);H(Nt);var Qr=I(Nt,2),eo=I(j(Qr)),yn=X(eo,!0);H(Qr),H(q);var to=I(q,2),Qt=X(to);H(te),H(c),Ae((ro,Uo,qi,Ui,Be,xt)=>{At(c,1,"card ".concat(v(u)?"status-ok":"status-unknown")),z(w,"#".concat(v(f).id??"?"??""," \xB7 ").concat((v(f).probe||"\u672A\u77E5\u63A2\u6D4B")??"")),At(m,1,"badge ".concat(v(u)?"ok":"unknown")),z(_,v(h)),z(x,ro),z(ne,Uo),z(pe,qi),z(Ee,Ui),z(Jr,Be),z(yn,xt),z(Qt,"\u7ED3\u675F\u539F\u56E0\u4EE3\u7801 \xB7 ".concat(v(f).end_reason??"\u672A\u8BB0\u5F55"??""))},[()=>tt(v(f).first_failure),()=>v(u)?tt(v(f).recovered_at):"\u672A\u77E5",()=>_e(v(f).first_failure)&&v(u)?Zr(v(f).recovered_at-v(f).first_failure):"\u672A\u786E\u5B9A",()=>tt(v(f).last_success),()=>tt(v(f).confirmed_at),()=>tt(v(f).recovery_first)]),V(a,c)},a=>{var f=r_();V(a,f)}),V(e,i),Et(),o()}var Qn=e=>!!e&&typeof e=="object"&&!Array.isArray(e),la=e=>Array.isArray(e)&&e.every(Qn);async function ml(e){if(!e.ok)return null;let t=await e.json();return!Qn(t)||t.schema_version!==1||["native_desktop","local_egress_control","channel_management","config_management","network_mutations","daemon"].some(r=>r in t&&typeof t[r]!="boolean")?null:t}async function hl(e){if(!e.ok)throw new Error("snapshot_http_error");let t=await e.json();if(!Qn(t)||t.schema_version!==1||!Qn(t.collector)||!la(t.samples)||!la(t.incidents)||!la(t.gaps)||t.samples.some(r=>typeof r.id!="string"))throw new Error("invalid_snapshot");return{...t,schema_version:1,collector:t.collector,samples:t.samples,incidents:t.incidents,gaps:t.gaps}}async function gl(e,t,r,n){if(!n())throw new Error("read_only");let o=new AbortController,i=setTimeout(()=>o.abort(),r);try{let s=await fetch(e,{method:"POST",signal:o.signal,cache:"no-store",credentials:"same-origin",headers:{"Content-Type":"application/json",Accept:"application/json"},body:JSON.stringify(t)}),a=await s.json().catch(()=>null);if(!s.ok)throw new Error(Qn(a)&&typeof a.error=="string"?a.error:"http_"+s.status);if(!Qn(a))throw new Error("invalid_response");return a}finally{clearTimeout(i)}}var wl="nmd-theme";function xl(e){return e==="light"||e==="dark"?e:"system"}function yl(){let e=document.querySelectorAll("[data-theme-choice]");function t(r){let n=document.documentElement;r==="system"?delete n.dataset.theme:n.dataset.theme=r,e.forEach(o=>o.setAttribute("aria-pressed",String(o.dataset.themeChoice===r)))}try{t(xl(localStorage.getItem(wl)))}catch{t("system")}e.forEach(r=>r.addEventListener("click",()=>{let n=xl(r.dataset.themeChoice);t(n);try{localStorage.setItem(wl,n)}catch{}}))}function n_(e){let t=new Date(e*1e3),r=t.toLocaleTimeString("zh-CN",{hour12:!1,hour:"2-digit",minute:"2-digit"});return"".concat(t.getMonth()+1,"/").concat(t.getDate()," ").concat(r)}function bl(e,t,r){let n=$=>document.getElementById($),o=($,M)=>{n($).textContent=M},i=Date.now()/1e3,s=e?.collector,a=s?.data_origin==="demo",f=s?.last_sample_at,u=_e(f)?i-f:null,h=_e(s?.expected_cycle_seconds)?s.expected_cycle_seconds:_e(s?.interval_seconds)?s.interval_seconds:30,c=Math.max(30,h*2),d=!t&&s?.state==="fresh"&&u!==null&&u>=-2&&u<=c,p=$=>d&&_e($.observed_at)&&i-$.observed_at>=-2&&i-$.observed_at<=c,w=!t&&s&&s.state!=="no_data"&&u!==null&&u>c;if(n("connection").hidden=d,n("snapshot-freshness").hidden=!d,o("snapshot-freshness",d?"".concat(Zr(Math.max(0,u)),"\u524D \xB7 \u6BCF 5 \u79D2\u5237\u65B0"):""),!d){let $=t?"".concat(t," \u5F53\u524D\u72B6\u6001\u672A\u77E5\uFF1B\u65E7\u8BB0\u5F55\u4EC5\u4F9B\u5386\u53F2\u53C2\u8003\u3002"):s&&s.state!=="no_data"?"\u8FC7\u671F\u6216\u65F6\u95F4\u65E0\u6548 \xB7 \u5F53\u524D\u7F51\u7EDC\u672A\u77E5 \xB7 \u91C7\u6837\u6709\u6548\u671F ".concat(c," \u79D2"):"\u5C1A\u65E0\u76D1\u63A7\u6570\u636E\u3002\u7F51\u7EDC\u72B6\u6001\u672A\u77E5\uFF0C\u8BF7\u901A\u8FC7 nmd CLI \u914D\u7F6E\u5E76\u542F\u52A8\u91C7\u96C6\u5668\u3002";o("connection",$)}o("collector-state",a?"\u6A21\u62DF\u6837\u672C":d?"\u6700\u8FD1\u6709\u91C7\u6837":"\u672A\u77E5"),r(a?"unknown":d?"success":w?"stale":"unknown"),o("collector-detail",a?"\u672A\u8FD0\u884C\u771F\u5B9E\u91C7\u96C6\u5668":d?"\u8FDB\u7A0B\u8FD0\u884C\u72B6\u6001\u672A\u9A8C\u8BC1":t?"\u65E0\u6CD5\u786E\u8BA4\u5F53\u524D\u76D1\u63A7\u72B6\u6001":s?.state==="no_data"?"\u5C1A\u65E0\u91C7\u96C6\u8BB0\u5F55":"\u6570\u636E\u4E0D\u65B0\u9C9C\u6216\u672A\u63D0\u4F9B"),n("sample-time").title=_e(f)?tt(f):"",o("sample-time",_e(f)?new Date(f*1e3).toLocaleTimeString("zh-CN",{hour12:!1,hour:"2-digit",minute:"2-digit",second:"2-digit"}):"\u2014"),o("sample-age",u===null?"\u6682\u65E0\u91C7\u6837\u65F6\u95F4":u<-2?"\u91C7\u6837\u65F6\u95F4\u5F02\u5E38":"".concat(Zr(Math.max(0,u)),"\u524D \xB7 \u672C\u5730\u65F6\u533A"));let m=(e?.incidents||[]).slice(0,100),_=m.filter($=>!_e($.recovered_at)&&!$.end_reason).length;o("incident-count",d?String(_):"\u672A\u77E5");let y=m.reduce(($,M)=>M.end_reason==="recovered"&&_e(M.recovered_at)?Math.max($,M.recovered_at):$,-1/0),E=d&&!_&&_e(y),S="\u4EC5\u8BA1\u5FEB\u7167\u5185\u4E8B\u4EF6";o("incident-note",E?"\u6700\u8FD1\u6062\u590D ".concat(n_(y)," \xB7 ").concat(S):S),n("incident-note").title=E?tt(y):"";let x=new Map;for(let $ of e?.samples||[])x.has($.id)||x.set($.id,$);return{samples:Array.from(x.values()).slice(0,100),incidents:m,gaps:(e?.gaps||[]).slice(0,100),fresh:d,recent:p}}function o_(){let e=Bi({samples:[],incidents:[],gaps:[],fresh:!1,recent:()=>!1}),t={view:e};return kr(ia,{target:document.getElementById("paths"),props:t}),kr(sa,{target:document.getElementById("gaps"),props:t}),kr(aa,{target:document.getElementById("probe-list"),props:t}),kr(fa,{target:document.getElementById("incident-list"),props:t}),e.set}return Il(i_);})();

/* Local viewer with explicit egress controls and save-only private Channel configuration. */
'use strict';
(() => {
  NmdRead.installTheme();
  const renderViews = NmdRead.mountViews();
  let busy = false, snapshot = null, failure = null, sources = null, pendingSelect = false, capabilities = null;
  const delayResults = new Map(), pendingDelay = new Set(), renameDrafts = new Map(), pendingRefresh = new Set();
  let pendingChannel = false, channelFormOpen = false, pendingPolicy = false, candidateDrafts = null, diagnoseReport = null, pendingDiagnose = false;
  let configState = null, configLoading = false, pendingConfig = false, daemonStatus = null;
  let exitState = null, pendingExit = false, exitEpoch = 0;
  let deployment = null, pendingDeployment = false, deploymentEpoch = 0, deploymentNotice = '';
  const $ = id => document.getElementById(id);
  const make = (tag, value, cls) => {
    const el = document.createElement(tag);
    if (value !== undefined) el.textContent = String(value);
    if (cls) el.className = cls;
    return el;
  };
  const text = (id, value) => { $(id).textContent = value; };
  const { finite, date } = NmdRead;
  const statusName = value => ({ success: '成功', failure: '失败', observed: '已观测', unknown: '未知', skipped: '已跳过' }[value] || '未知');
  const badge = (status, label) => make('span', label || statusName(status), `badge ${status === 'success' ? 'ok' : status === 'failure' ? 'fail' : 'unknown'}`);
  const svgNS = 'http://www.w3.org/2000/svg';
  const svgNode = (name, attrs) => {
    const node = document.createElementNS(svgNS, name);
    for (const [key, value] of Object.entries(attrs)) node.setAttribute(key, value);
    return node;
  };
  const statusIcon = kind => {
    const svg = svgNode('svg', { viewBox: '0 0 14 14', width: '14', height: '14', 'aria-hidden': 'true' });
    svg.classList.add('status-icon');
    const stroke = { fill: 'none', stroke: 'currentColor', 'stroke-width': '1.6', 'stroke-linecap': 'round', 'stroke-linejoin': 'round' };
    if (kind === 'success') svg.append(svgNode('path', { ...stroke, d: 'M3.2 7.3 5.7 9.8 10.8 4.2' }));
    else if (kind === 'failure') svg.append(svgNode('path', { ...stroke, d: 'M4 4 10 10M10 4 4 10' }));
    else if (kind === 'stale') {
      svg.append(svgNode('circle', { ...stroke, cx: '7', cy: '7', r: '4.4' }));
      svg.append(svgNode('path', { ...stroke, d: 'M7 4.3V7.1L9.1 8.3' }));
    } else if (kind === 'node' || kind === 'selected-node') {
      svg.append(svgNode('circle', { ...stroke, cx: '7', cy: '7', r: '5.8', 'stroke-width': '1' }));
      svg.append(svgNode('path', { ...stroke, 'stroke-width': '1', d: kind === 'selected-node'
        ? 'M4 7l2 2 4-4' : 'M1.5 7h11M7 1.2q-5 5.8 0 11.6q5-5.8 0-11.6' }));
    } else {
      svg.append(svgNode('path', { ...stroke, d: 'M5.2 5.5a1.9 1.9 0 1 1 3.1 1.5c-.6.4-1.1.8-1.1 1.6' }));
      svg.append(svgNode('circle', { cx: '7.2', cy: '11', r: '.75', fill: 'currentColor' }));
    }
    return svg;
  };
  function placeCollectorMark(kind) {
    const stateEl = $('collector-state');
    let row = stateEl.parentElement;
    if (!row.classList.contains('metric-line')) {
      row = document.createElement('div');
      row.className = 'metric-line';
      stateEl.replaceWith(row);
      row.append(stateEl);
    }
    const mark = statusIcon(kind);
    mark.classList.add('sample-mark');
    if (kind === 'success') mark.classList.add('ok');
    const previous = row.querySelector(':scope > .sample-mark');
    if (previous) previous.replaceWith(mark); else row.prepend(mark);
    const card = row.closest('article');
    card.classList.toggle('status-ok', kind === 'success');
    card.classList.toggle('status-fail', false);
    card.classList.toggle('status-unknown', kind !== 'success');
  }
  const empty = value => make('div', value, 'empty');
  const controlsEnabled = () => capabilities?.platform === 'linux' && capabilities?.local_egress_control === true && snapshot?.collector?.data_origin !== 'demo';
  const channelManagementEnabled = () => controlsEnabled() && capabilities?.channel_management === true;
  const deploymentEnabled = () => controlsEnabled() && capabilities?.network_mutations === true;
  const deploymentBusy = () => pendingDeployment || deployment?.status === 'running';
  const deploymentReady = () => deploymentEnabled() && deployment !== null && !deploymentBusy() && !pendingSelect;
  // Monitor-config editing is the macOS write path; demo stays fully read-only.
  const configManagementEnabled = () => capabilities?.config_management === true && snapshot?.collector?.data_origin !== 'demo';
  const exitReady = () => capabilities?.daemon === true && !!exitState && !exitState.unsupported
    && !exitState.config_error && !!exitState.configured;
  const exitReasons = {
    tailscale_missing: '读不到 Tailscale 命令。仍可手写 Tailnet 地址和端口。',
    tailscale_unavailable: '读不到 Tailscale 通告的出口节点。仍可手写 Tailnet 地址和端口。',
    command_failed: '读不到 Tailscale 通告的出口节点。仍可手写 Tailnet 地址和端口。',
    timeout: '读取 Tailscale 出口列表超时。仍可手写 Tailnet 地址和端口。',
    invalid_json: 'Tailscale 状态无法解析。仍可手写 Tailnet 地址和端口。',
    invalid_status: 'Tailscale 状态无法解析。仍可手写 Tailnet 地址和端口。',
    invalid_text: 'Tailscale 状态无法解析。仍可手写 Tailnet 地址和端口。',
    output_too_large: 'Tailscale 状态过大，没有采用。仍可手写 Tailnet 地址和端口。',
    no_advertised_exits: '当前没有通告的 Tailscale 出口节点。仍可手写 Tailnet 地址和端口。',
    no_usable_tailnet_address: '通告的出口节点没有可用的 Tailnet 地址。仍可手写 Tailnet 地址和端口。',
  };
  const exitErrors = {
    invalid_server: '地址须是 Tailnet 字面 IP（100.64.0.0/10 或 fd7a:115c:a1e0::/48）。',
    invalid_port: '端口须为 1–65535 的整数。',
    ssh_port_not_allowed: '不能使用端口 22。',
    placeholder_inputs: '文档占位地址不能保存。',
    placeholder_server_requires_placeholder_port: '文档占位地址不能保存。',
    invalid_proxy_name: '代理名需以字母或数字开头，最长 32，不能是 DIRECT、REJECT 或 Tailscale-Direct。',
    invalid_inputs: '接管出口格式无效。',
    invalid_body: '输入无效，请检查地址和端口。',
    config_unreadable: '读不到 daemon.json，没有写入。',
    config_not_regular: 'daemon.json 不是普通文件，没有写入。',
    config_group_or_world_writable: 'daemon.json 或其目录可被其他用户写入，没有保存。',
    config_owner_changed: 'daemon.json 的所有者不是当前用户，没有写入。',
    read_only: '此面板不能保存接管出口。',
  };
  const exitNodeVisible = node => node && typeof node.server === 'string' && node.server.length > 0
    && node.server !== 'custom'
    && (node.hostname == null || typeof node.hostname === 'string')
    && (node.dns_name == null || typeof node.dns_name === 'string');
  const exitTitle = node => node.hostname || node.magic_dns || node.server;
  const exitDetail = node => {
    const parts = [];
    if (node.dns_name && node.dns_name !== node.hostname) parts.push(node.dns_name);
    if (node.server !== exitTitle(node)) parts.push(node.server);
    parts.push(node.online === true ? '在线' : '离线');
    if (node.tailscale_exit_active === true) parts.push('当前 Tailscale 出口');
    return parts.join(' · ');
  };
  function buildExitChoice(value, title, detail, checked) {
    const input = document.createElement('input');
    input.type = 'radio';
    input.name = 'takeover-exit';
    input.value = value;
    input.checked = checked;
    const label = make('label', undefined, 'node-row' + (checked ? ' active' : ''));
    label.append(input, make('span', title, 'node-name'));
    if (detail) label.append(make('span', detail, 'node-id'));
    return label;
  }
  function syncExitChoice() {
    const selected = document.querySelector('#takeover-exit-list input[name="takeover-exit"]:checked');
    document.querySelectorAll('#takeover-exit-list .node-row').forEach(row => {
      const input = row.querySelector('input');
      row.classList.toggle('active', !!(input && input.checked));
    });
    const custom = !selected || selected.value === 'custom';
    $('takeover-exit-server-label').hidden = !custom;
    $('takeover-exit-server').required = custom;
  }
  function collectExitBody() {
    const selected = document.querySelector('#takeover-exit-list input[name="takeover-exit"]:checked');
    if (!selected) return null;
    const server = selected.value === 'custom' ? $('takeover-exit-server').value.trim() : selected.value;
    const port = Number($('takeover-exit-port').value);
    if (!server || !Number.isInteger(port) || port < 1 || port > 65535) return null;
    const body = { server, port };
    const name = $('takeover-exit-name').value.trim();
    if (name) body.proxy_name = name;
    return body;
  }
  function renderTakeoverExit() {
    const form = $('takeover-exit-form');
    const show = capabilities?.daemon === true && !!exitState && !exitState.unsupported;
    form.hidden = !show;
    if (!show) return;
    $('takeover-exit-fields').disabled = !exitReady() || pendingExit;
    if (exitState.dirty) return;
    let status = '';
    if (exitState.config_error) status = '读不到 daemon.json，面板不会新建这份文件。';
    else if (exitState.load_error && !(exitState.nodes || []).length) status = '读取出口列表失败。仍可手写已保存的地址和端口。';
    else if (exitState.availability !== 'ok') status = exitReasons[exitState.reason] || '读不到 Tailscale 通告的出口节点。仍可手写 Tailnet 地址和端口。';
    if (Number.isInteger(exitState.skipped) && exitState.skipped > 0) {
      status = `${status ? status + ' ' : ''}另有 ${exitState.skipped} 个通告节点没有可用的 Tailnet 地址，不能当作 SOCKS 目标。`;
    }
    text('takeover-exit-status', status);
    const configured = exitState.configured || {};
    $('takeover-exit-name').value = typeof configured.proxy_name === 'string' ? configured.proxy_name : '';
    $('takeover-exit-port').value = Number.isInteger(configured.port) ? String(configured.port) : '';
    $('takeover-exit-server').value = typeof configured.server === 'string' ? configured.server : '';
    const nodes = (Array.isArray(exitState.nodes) ? exitState.nodes : []).filter(exitNodeVisible);
    const saved = typeof configured.server === 'string' ? configured.server : '';
    const matched = nodes.some(node => node.server === saved);
    const list = $('takeover-exit-list');
    list.replaceChildren();
    for (const node of nodes) {
      list.append(buildExitChoice(node.server, exitTitle(node), exitDetail(node), node.server === saved));
    }
    list.append(buildExitChoice('custom', '自定义地址', '手填 Tailnet IP 和端口', !matched));
    syncExitChoice();
  }
  function renderDaemonCard() {
    const daemonOn = capabilities?.daemon === true;
    $('daemon-card').hidden = !daemonOn;
    if (daemonOn) {
      const status = daemonStatus || {};
      const unreachable = capabilities.daemon_available === false || daemonStatus == null
        || typeof status.error === 'string';
      // Trust the supervisor status once it has loaded. A stale capabilities
      // bit must not keep the card saying 接管中 after a stop.
      const active = status.takeover_active === true
        || (status.takeover_active == null && capabilities.takeover_active === true);
      $('daemon-detail').classList.toggle('risk', unreachable || status.phase === 'needs_rollback');
      if (unreachable) {
        text('daemon-state', '守护不可达');
        text('daemon-detail', '连不上 root 管理器。这不是健康直连；若接管还在，用另一终端执行 sudo nmd macos rollback。');
        $('daemon-stop').hidden = false;
      } else {
        const phaseText = active ? '接管中' : status.phase === 'rolled_back' ? '已回退 · 直连'
          : status.phase === 'needs_rollback' ? '回退未完成' : '直连';
        text('daemon-state', phaseText);
        const remaining = active && Number.isInteger(status.rollback_after_remaining_seconds)
          ? ` · 安全回退剩余 ${status.rollback_after_remaining_seconds} 秒`
          : '';
        text('daemon-detail', `开机策略：${status.on_boot ? '自动接管' : '保持直连'}${status.result ? ` · 上次结果：${status.result}` : ''}${status.failures ? ` · 连续故障周期 ${status.failures}` : ''}${remaining}`);
        $('daemon-stop').hidden = !(active || status.phase === 'needs_rollback');
      }
    }
    renderTakeoverExit();
  }
  const channelLabel = channel => channel.display_name || channel.id;
  const connectionLabel = kind => ({ subscription: '订阅 · URL 已隐藏', tailnet: 'SOCKS5 · Tailnet 路径', proxy: 'SOCKS5 · 普通路径' }[kind] || '未知通道');
  const postJSON = (path, body, timeoutMs = 8000, guard = controlsEnabled) =>
    NmdRead.postJSON(path, body, timeoutMs, guard);
  const controlErrors = {
    read_only: '此环境仅支持只读诊断；出口控制不可用。', invalid_body: '输入无效或过长，请检查字段。',
    node_not_found: '节点不存在，可能已随订阅刷新变化。', node_not_deployed_apply_first: '节点未部署。请先应用配置。',
    selection_outcome_unknown_read_status_before_retry: '切换结果不确定，已停止重试；请刷新查看当前出口。',
    delay_test_failed: '测速失败或该节点当前不可达。', source_operation_busy: '操作冲突，请稍后重试。',
    deployment_busy: '已有部署或管理操作正在运行，请稍后重试。',
    deployment_authorization_incomplete: '图形授权或系统命令未完成。请检查本机授权窗口，或在终端运行 nmd apply 查看原因。',
    deployment_authorization_unavailable: '系统图形授权不可用，请在终端运行 nmd apply。',
    deployment_unavailable: '当前安装无法从面板部署，请在终端运行 nmd apply。',
    deployment_failed: '部署未完成或验证失败。请查看网关状态，确认后再重试。',
    deployment_selection_failed: '配置已应用，切换未确认。请核对当前出口。',
    auto_not_configured: '自动切换尚未配置。', auto_legacy_payload_removed: '旧版主备参数已移除；请使用候选列表配置或更新候选。',
    invalid_channel_name: '显示名称须为 1–128 个字符，不能含控制字符。', source_already_exists: '通道 ID 已存在，请使用另一个 ID。',
    invalid_source_id: '通道 ID 需以小写字母开头，只含小写字母、数字和短横线，最长 32 字符。',
    subscription_requires_https_url: '订阅需使用 HTTPS 443 URL，不能含用户名、密码或片段。',
    proxy_requires_literal_non_tailnet_ip: '普通路径代理需使用非 Tailnet 的 IP 地址。', tailnet_requires_literal_tailnet_ip: 'Tailnet 通道需使用 Tailnet IP 地址。',
    invalid_proxy_port: '端口须为 1–65535。', auto_candidates_must_differ: '候选节点必须互不相同。', auto_node_not_in_inventory: '请按优先级选择 2–8 个有效缓存节点。',
    auto_invalid_parameters: '参数无效。', auto_invalid_action: '操作无效。', sources_unavailable: '私有来源数据不可用。',
    subscription_source_not_found: '未找到该订阅通道；只有订阅通道可以刷新。',
    subscription_fetch_failed: '订阅下载失败；已保留原有节点缓存，可稍后重试。',
    subscription_timeout: '订阅下载超时；已保留原有节点缓存，可稍后重试。',
    subscription_http_error_no_redirects: '订阅服务器返回错误（不跟随重定向）；已保留原有节点缓存。',
    subscription_too_large: '订阅内容超出大小上限；已保留原有节点缓存。',
    provider_requires_proxies_mapping: '订阅内容缺少有效的 proxies 节点列表。',
    provider_requires_1_to_256_nodes: '订阅节点数量须在 1–256 之间。',
    invalid_provider_yaml: '订阅内容不是有效的 YAML。', invalid_yaml_keys: '订阅 YAML 含重复或非字符串键。',
    unsupported_yaml_alias_or_tag: '订阅 YAML 含不支持的别名或标签。',
    duplicate_proxy_name: '订阅内存在重复的节点名称。', invalid_or_unsupported_proxy_node: '订阅包含无效或不支持的节点。',
    selected_node_would_disappear_choose_another_first: '当前选中节点会随刷新消失；请先切换到其他节点再刷新。',
    yaml_dependency_missing_PyYAML_6_0_3: '缺少 PyYAML 6.0.3 依赖，无法解析订阅。'
  };
  const autoEventNames = {
    auto_engaged: '自动接管', auto_switch: '自动切换', auto_switch_failed: '切换失败', auto_verify_adopted: '切换确认',
    auto_suspended: '自动挂起', auto_resumed: '自动恢复', manual_engage: '手动选择候选',
    candidate_changed: '候选变化', controller_unreachable: '控制器不可达',
    all_unhealthy: '全部候选不健康', auto_error: '评估异常'
  };
  const runtimeStateNames = {
    paused: '已暂停', suspended: '候选缺失 · 评估挂起', pending_verify: '切换待确认',
    all_unhealthy: '全部候选不健康 · 保持当前出口', engaging: '等待首次接管',
    active: '当前候选健康', failing: '当前候选失败计数中', recovering: '高优先候选恢复计数中'
  };
  const diagnoseProbeNames = {
    direct_foreign: '本机直连外网', egress_cn: '国内直连',
    egress_foreign: '经节点访问外网', egress_exit_ip: '经节点出口 IP（免 DNS）'
  };
  const diagnoseHealthNames = { ok: '健康', fail: '失败', controller_unreachable: '控制器故障', skipped: '未探测' };
  const diagnoseTcpNames = { ok: 'TCP 可达', refused: 'TCP 拒绝', timeout: 'TCP 超时', unreachable: 'TCP 不可达', skipped: '跳过' };
  const diagnoseHints = {
    egress_healthy: '各层探测均正常，出口链路健康。',
    local_internet_down: '本机直连外网失败：先排查本地网络与路由，与出口节点无关。',
    node_service_down: '候选全部失测且节点主机拒绝连接：节点服务疑似停机，可切换其他候选。',
    node_network_unreachable: '候选节点 TCP 连接超时或不可达：到节点的网络路径不通或被丢弃。',
    node_service_unresponsive: '节点端口接受 TCP 但健康检查与链路均无响应：服务疑似挂起（不退出）或节点侧出口故障；记录窗口后到节点上查服务日志。',
    exit_dns_poisoned: '出口 IP 可达但域名访问失败：疑似出口侧解析故障；注意高延迟劣化链路也会让解析超时而出现同样组合，先看各层耗时再定论（手册 3.3）。',
    egress_degraded: '链路可用但经节点耗时超过 3 秒：中继路径劣化，可考虑切换候选。',
    controller_unreachable: '本地控制器探测故障：不能据此判定节点失效，请检查核心与控制器。',
    egress_anomaly: '失败组合未命中固定结论：请按诊断手册 3.3 人工排查。'
  };
  function note(message) { text('egress-action-note', message || ''); }
  function renderChannels() {
    const canManage = channelManagementEnabled();
    if (!canManage) channelFormOpen = false;
    const toggle = $('channel-add-toggle');
    toggle.hidden = !canManage;
    toggle.setAttribute('aria-expanded', channelFormOpen ? 'true' : 'false');
    $('channel-add-form').hidden = !channelFormOpen;
    $('channel-create-fields').disabled = !canManage || pendingChannel;
    const subscription = $('channel-kind').value === 'subscription';
    $('channel-subscription-fields').hidden = !subscription;
    $('channel-subscription-fields').disabled = !subscription || !canManage || pendingChannel;
    $('channel-proxy-fields').hidden = subscription;
    $('channel-proxy-fields').disabled = subscription || !canManage || pendingChannel;
    $('channel-add-submit').disabled = !canManage || pendingChannel;
    $('subscription-hint').hidden = !canManage || !sources?.sources?.some(channel => channel.kind === 'subscription');
    // Preserve an in-progress rename across read-only polling refreshes.
    if (canManage && !pendingChannel && $('channel-list').contains(document.activeElement) && document.activeElement.matches('input')) return;
    $('channel-list').replaceChildren();
    const channels = (sources?.sources || []).slice(0, 32);
    if (!channels.length) $('channel-list').append(make('p', canManage ? '尚无通道，可先保存通道配置。' : '只读 · 不读取私有通道配置', 'muted'));
    for (const channel of channels) {
      const item = make('div', undefined, 'channel-row');
      item.append(make('h3', channelLabel(channel)), make('p', `${channel.id} · ${connectionLabel(channel.kind)} · ${channel.node_count} 个缓存节点`, 'muted'));
      if (canManage) {
        const form = make('form', undefined, 'channel-rename-form');
        form.dataset.channel = channel.id;
        const label = make('label', '显示名称');
        const input = make('input'); input.name = 'display_name'; input.required = true; input.maxLength = 128;
        input.value = renameDrafts.get(channel.id) ?? channelLabel(channel); input.disabled = pendingChannel;
        input.addEventListener('input', () => renameDrafts.set(channel.id, input.value));
        label.append(input);
        const button = make('button', '重命名'); button.type = 'submit'; button.disabled = pendingChannel;
        form.append(label, button);
        // Subscription channels can be refreshed in place; one explicit HTTPS
        // fetch per click, never automatic, never for manual proxy channels.
        if (channel.kind === 'subscription') {
          const refreshing = pendingRefresh.has(channel.id);
          const refresh = make('button', refreshing ? '更新中…' : '更新订阅');
          refresh.type = 'button'; refresh.dataset.refresh = channel.id;
          refresh.disabled = refreshing || pendingChannel;
          form.append(refresh);
        }
        item.append(form);
      }
      $('channel-list').append(item);
    }
  }
  function fillCandidateSelect(select, nodes, preferred) {
    select.replaceChildren(make('option', '请选择节点'));
    select.firstElementChild.value = '';
    for (const node of nodes) {
      const channel = sources?.sources?.find(row => row.id === node.source);
      const option = make('option', `${channel ? channelLabel(channel) : node.source} · ${node.display || node.id}`);
      option.value = node.id; select.append(option);
    }
    select.value = nodes.some(node => node.id === preferred) ? preferred : '';
    select.disabled = !controlsEnabled() || pendingPolicy;
  }
  function renderCandidateRows(nodes, auto) {
    const box = $('auto-candidate-rows');
    // Preserve an open dropdown across read-only polling refreshes; row
    // buttons may rebuild immediately after moving or removing a candidate.
    const editing = box.contains(document.activeElement) && document.activeElement.matches('select');
    if (pendingPolicy || editing || sources === null) return;  // Never seed drafts before the policy data arrives.
    if (candidateDrafts === null) {
      candidateDrafts = Array.isArray(auto?.candidates) ? auto.candidates.map(pin => pin.node).filter(Boolean) : [];
      while (candidateDrafts.length < 2) candidateDrafts.push('');
    }
    box.replaceChildren();
    candidateDrafts.forEach((id, index) => {
      const row = make('div', undefined, 'candidate-row');
      const label = make('label', `候选 ${index + 1}`);
      const select = make('select');
      select.dataset.rank = index;
      fillCandidateSelect(select, nodes, id);
      label.append(select);
      const up = make('button', '↑', 'candidate-move');
      up.type = 'button'; up.dataset.move = 'up'; up.dataset.rank = index;
      up.disabled = index === 0 || !controlsEnabled() || pendingPolicy;
      const down = make('button', '↓', 'candidate-move');
      down.type = 'button'; down.dataset.move = 'down'; down.dataset.rank = index;
      down.disabled = index === candidateDrafts.length - 1 || !controlsEnabled() || pendingPolicy;
      const remove = make('button', '✕', 'candidate-remove');
      remove.type = 'button'; remove.dataset.rank = index;
      remove.disabled = candidateDrafts.length <= 2 || !controlsEnabled() || pendingPolicy;
      row.append(label, up, down, remove);
      box.append(row);
    });
    $('auto-add-candidate').disabled = !controlsEnabled() || pendingPolicy || candidateDrafts.length >= 8;
  }
  function renderDiagnose() {
    const canControl = controlsEnabled();
    $('diagnose-scope').hidden = !canControl;
    $('diagnose-run').disabled = !canControl || pendingDiagnose;
    $('diagnose-run').textContent = pendingDiagnose ? '排查中…' : '一键排查';
    const box = $('diagnose-results');
    box.replaceChildren();
    if (!canControl) {
      box.append(empty('仅 Linux 出口控制环境可用一键排查。'));
      return;
    }
    if (!diagnoseReport) return;
    for (const [key, label] of Object.entries(diagnoseProbeNames)) {
      const probe = diagnoseReport.probes?.[key];
      if (!probe) continue;
      const row = make('div', undefined, 'diagnose-row');
      row.append(make('span', label),
        badge(probe.status === 'ok' ? 'success' : 'failure', probe.status === 'ok' ? '成功' : `失败（${probe.error || '未知'}）`),
        make('span', finite(probe.total_ms) ? `${probe.total_ms} ms` : '—', 'diagnose-ms'));
      box.append(row);
    }
    for (const candidate of (Array.isArray(diagnoseReport.candidates) ? diagnoseReport.candidates : [])) {
      const node = (sources?.nodes || []).find(item => item.id === candidate.node);
      const health = candidate.health === 'ok' && finite(candidate.delay_ms)
        ? `健康 ${candidate.delay_ms} ms` : diagnoseHealthNames[candidate.health] || '未知';
      const tcp = candidate.tcp === 'skipped' ? 'TCP 跳过（非 Tailnet 路径）' : diagnoseTcpNames[candidate.tcp] || '—';
      const row = make('div', undefined, 'diagnose-row');
      row.append(make('span', `候选 · ${node?.display || candidate.node}`),
        badge(candidate.health === 'ok' ? 'success' : candidate.health === 'fail' ? 'failure' : 'unknown', health),
        make('span', tcp, 'diagnose-ms'));
      box.append(row);
    }
    const code = diagnoseReport.verdict?.code;
    box.append(make('p', `结论：${diagnoseHints[code] || '结论未知，请按诊断手册 3.3 人工排查。'}`,
      'diagnose-verdict ' + (code === 'egress_healthy' ? 'ok' : 'fail')));
  }
  async function runDiagnose() {
    if (!controlsEnabled() || pendingDiagnose) return;
    pendingDiagnose = true; note('正在分层探测（最长约 15 秒）…'); render();
    try {
      const data = await postJSON('/api/egress/diagnose', {}, 30000);
      if (data?.schema_version !== 1 || !data.verdict?.code || !data.probes) throw new Error('invalid_response');
      diagnoseReport = data; note('');
    } catch (error) {
      diagnoseReport = null;
      note(controlErrors[error.message] || '一键排查失败，请稍后重试。');
    } finally { pendingDiagnose = false; render(); }
  }
  $('diagnose-run').addEventListener('click', runDiagnose);
  const configErrors = {
    read_only: '此环境不支持在面板编辑监控配置。', invalid_body: '请求无效或过长，请检查字段。',
    config_unavailable: '配置文件读取或写入失败，请检查目录权限。', config_invalid: '当前配置文件无效；请先运行 nmd monitor config-check 修正后再编辑。',
    unsupported_schema: '不支持的配置 schema 版本。', invalid_config_keys: '含未知配置字段。',
    invalid_interval_seconds: '采样周期须为 5–3600 秒。', invalid_timeout_seconds: '探测超时须为 1–30 秒。',
    invalid_retention_hours: '保留时长须为 24–720 小时。', invalid_max_samples: '样本上限须为 100–200000 的整数。',
    invalid_probes: '探测项最多 16 个。', invalid_probe_keys: '探测项含未知字段。',
    invalid_probe_id: '探测 ID 需为 1–48 位字母、数字、下划线或短横线，不能重复，也不能是 local。',
    invalid_enabled: '启用状态无效。', invalid_probe_type_or_path: '探测类型或路径无效。',
    invalid_target: '目标格式无效（仅可打印字符，最长 1024）。', port_required: 'TCP/TLS 目标需包含端口（如 example.com:443）。',
    proxy_requires_http: '仅 HTTP 探测可使用显式代理路径。', invalid_url: 'URL 无效；不能包含用户名、密码、查询串或片段。',
    unexpected_proxy: '系统默认路径不能指定代理。', duplicate_config_key: '配置文件含重复键。', config_too_large: '配置内容过大。'
  };
  const probeTypeNames = { http: 'HTTP(S)', dns: 'DNS', tcp: 'TCP', tls: 'TLS' };
  const configFieldIds = { interval_seconds: 'config-interval', timeout_seconds: 'config-timeout',
                           retention_hours: 'config-retention', max_samples: 'config-max-samples' };
  function syncProxyField(row) {
    // Only explicit-proxy HTTP probes carry a proxy URL; the validator requires one there.
    const proxy = row.querySelector('[name=proxy]');
    const proxyOn = row.querySelector('[name=path]').value === 'proxy' && row.querySelector('[name=type]').value === 'http';
    proxy.closest('label').hidden = !proxyOn;
    proxy.required = proxyOn;
  }
  function probeRowConfig(row) {
    const probe = { id: row.querySelector('[name=id]').value.trim(),
                    type: row.querySelector('[name=type]').value,
                    target: row.querySelector('[name=target]').value.trim(),
                    path: row.querySelector('[name=path]').value,
                    enabled: row.querySelector('[name=enabled]').checked };
    if (probe.path === 'proxy') probe.proxy = row.querySelector('[name=proxy]').value.trim();
    return probe;
  }
  function buildProbeRow(probe) {
    const row = make('div', undefined, 'probe-row');
    const idLabel = make('label', '探测 ID');
    const idInput = make('input'); idInput.name = 'id'; idInput.required = true; idInput.maxLength = 48;
    idInput.pattern = '[A-Za-z0-9_-]{1,48}'; idInput.value = probe.id || '';
    idInput.autocomplete = 'off'; idInput.spellcheck = false;
    idLabel.append(idInput);
    const typeLabel = make('label', '类型');
    const typeSelect = make('select'); typeSelect.name = 'type';
    for (const [value, label] of Object.entries(probeTypeNames)) {
      const option = make('option', label); option.value = value; typeSelect.append(option);
    }
    typeSelect.value = probe.type && probeTypeNames[probe.type] ? probe.type : 'http';
    typeLabel.append(typeSelect);
    const targetLabel = make('label', '目标');
    const targetInput = make('input'); targetInput.name = 'target'; targetInput.required = true;
    targetInput.maxLength = 1024; targetInput.value = probe.target || '';
    targetInput.autocomplete = 'off'; targetInput.spellcheck = false;
    targetLabel.append(targetInput);
    const pathLabel = make('label', '路径');
    const pathSelect = make('select'); pathSelect.name = 'path';
    const systemOption = make('option', '系统默认路径'); systemOption.value = 'system';
    const proxyOption = make('option', '显式代理路径'); proxyOption.value = 'proxy';
    pathSelect.append(systemOption, proxyOption);
    pathSelect.value = probe.path === 'proxy' ? 'proxy' : 'system';
    pathLabel.append(pathSelect);
    const proxyLabel = make('label', '代理 URL（http/https/socks5）');
    const proxyInput = make('input'); proxyInput.name = 'proxy'; proxyInput.required = true;
    proxyInput.maxLength = 1024; proxyInput.value = probe.proxy || '';
    proxyInput.autocomplete = 'off'; proxyInput.spellcheck = false;
    proxyLabel.append(proxyInput);
    const enabledLabel = make('label', '启用');
    const enabledInput = make('input'); enabledInput.type = 'checkbox'; enabledInput.name = 'enabled';
    enabledInput.checked = probe.enabled !== false;
    enabledLabel.append(enabledInput);
    const remove = make('button', '移除'); remove.type = 'button'; remove.className = 'probe-remove';
    row.append(idLabel, typeLabel, targetLabel, pathLabel, proxyLabel, enabledLabel, remove);
    syncProxyField(row);
    return row;
  }
  function renderConfigProbes(probes) {
    const box = $('config-probe-list');
    if (box.contains(document.activeElement) && document.activeElement.matches('input, select')) return;
    box.replaceChildren();
    if (!probes.length) box.append(make('p', '暂无探测项 · 添加并保存后，须手动启动采集', 'muted'));
    else for (const probe of probes.slice(0, 16)) box.append(buildProbeRow(probe));
  }
  function renderConfig() {
    if (!configState) { text('config-path', '配置文件路径未知。'); return; }
    text('config-path', `配置文件：${configState.path || '未知'}${configState.exists ? '' : '（尚未创建，保存后新建该文件）'}`);
    const form = $('monitor-config-form');
    const editing = configState.dirty || pendingConfig
      || (form.contains(document.activeElement) && document.activeElement.matches('input, select'));
    if (!editing && configState.config) {
      for (const [key, id] of Object.entries(configFieldIds)) $(id).value = configState.config[key];
      renderConfigProbes(Array.isArray(configState.config.probes) ? configState.config.probes : []);
    }
    $('config-probe-add').disabled = !configManagementEnabled() || pendingConfig
      || $('config-probe-list').querySelectorAll('.probe-row').length >= 16;
    $('config-save').disabled = !configManagementEnabled() || pendingConfig;
    $('monitor-config-fields').disabled = pendingConfig;
  }
  function markConfigDirty() {
    if (!configState) return;
    configState = { ...configState, dirty: true };
    renderConfig();
  }
  async function loadConfig(force = false) {
    if (!configManagementEnabled() || configLoading || pendingConfig) return;
    if (!force && configState) return;
    if (configState?.dirty) return;  // Never reload over an in-progress edit.
    const previous = configState;
    configLoading = true;
    try {
      const response = await fetch('/api/config', { cache: 'no-store', credentials: 'same-origin', headers: { Accept: 'application/json' } });
      const data = await response.json().catch(() => null);
      if (!response.ok || data?.schema_version !== 1 || typeof data.config !== 'object') throw new Error('failed');
      // Editing or saving replaces configState while the read is pending.
      if (configState !== previous || pendingConfig || !configManagementEnabled()) return;
      configState = { path: data.config_path, exists: data.exists === true, config: data.config, dirty: false };
    } catch {
      text('config-note', '读取配置失败；请稍后重试，或用 nmd monitor config-check 检查现有文件。');
    } finally {
      configLoading = false; renderConfig();
    }
  }
  function gatherConfig() {
    const config = {};
    for (const [key, id] of Object.entries(configFieldIds)) {
      const value = Number($(id).value);
      if (Number.isFinite(value)) config[key] = value;
    }
    config.max_samples = Math.trunc(config.max_samples);
    config.probes = Array.from($('config-probe-list').querySelectorAll('.probe-row')).map(probeRowConfig);
    const readonlyConfig = configState && configState.config && configState.config.macos_readonly;
    if (readonlyConfig && typeof readonlyConfig === 'object' && !Array.isArray(readonlyConfig)) {
      config.macos_readonly = readonlyConfig;
    }
    return config;
  }
  function render() {
    const demoMode = snapshot?.collector?.data_origin === 'demo';
    const canControl = controlsEnabled();
    $('auto-actions').hidden = !canControl;
    const mode = canControl ? '观察与出口控制' : configManagementEnabled() ? '观察与配置编辑' : '只读观察模式';
    text('sidebar-mode', capabilities?.daemon ? (configManagementEnabled() ? '配置编辑与守护管理' : '观察与守护管理') : mode);
    $('demo-notice').hidden = !demoMode;
    const platformName = { macos: 'macOS', linux: 'Linux', windows: 'Windows', unsupported: '未支持的平台' }[capabilities?.platform];
    text('platform-name', platformName || '平台未知');
    const configHint = configManagementEnabled() ? '；监控配置可在「设置与帮助」页编辑。' : '。';
    const daemonHint = capabilities?.daemon === true ? '；守护状态见常驻守护卡片' : '；常驻守护可选（nmd macos daemon）';
    const platformNote = capabilities?.platform === 'macos'
      ? ` · systemd 与网络管理不支持${daemonHint}；不读取出口来源配置${configHint}`
      : capabilities?.platform === 'windows'
        ? ` · 计划任务在登录后采集；不管理系统网络或出口来源${configHint}`
        : '';
    text('platform-capabilities', platformName ? `${platformName} · ${canControl ? '本机出口控制' : configManagementEnabled() ? '只读诊断与配置编辑' : '出口只读'}${platformNote}` : '平台能力未知。');
    renderDaemonCard();
    $('config-card').hidden = !configManagementEnabled();
    $('config-unavailable').hidden = configManagementEnabled() || capabilities === null;
    if (configManagementEnabled() && !configState && !configLoading) loadConfig();
    renderConfig();
    renderChannels();
    const nodes = Array.isArray(sources?.nodes) ? sources.nodes : [];
    const displayOf = id => { const node = nodes.find(item => item.id === id); return node?.display || id; };
    const canDeploy = deploymentEnabled();
    $('egress-deployment').hidden = !canDeploy;
    $('egress-apply').disabled = !deploymentReady();
    let deploymentStatus = deploymentNotice;
    if (deploymentBusy()) deploymentStatus = '正在应用配置，请留意本机系统授权窗口。';
    else if (!deploymentStatus && deployment?.status === 'succeeded') {
      deploymentStatus = deployment.node ? `配置已应用，已切换到 ${displayOf(deployment.node)} 并读回确认。` : '配置已应用并通过验证。';
    } else if (!deploymentStatus && deployment?.status === 'failed') {
      deploymentStatus = controlErrors[deployment.error] || controlErrors.deployment_failed;
    } else if (!deploymentStatus && !deployment) deploymentStatus = '暂时无法读取部署状态。';
    text('egress-deployment-status', deploymentStatus);
    const selected = sources?.controller === 'observed' ? sources.active : null;
    text('egress-active', selected ? `当前出口 · ${displayOf(selected)}` : '当前出口未知');
    $('egress-sources').replaceChildren();
    for (const source of (sources?.sources || []).slice(0, 32)) {
      $('egress-sources').append(make('p', `${channelLabel(source)} · ${connectionLabel(source.kind)} · ${source.node_count} 个缓存节点`, 'muted'));
    }
    const auto = sources?.auto || null;
    const view = NmdRead.overview(snapshot, failure, placeCollectorMark);
    const runtime = view.fresh && auto?.enabled && !auto.paused ? snapshot?.collector?.auto_runtime : null;
    text('node-hint', canControl ? '点选切换 · 单节点手动测速 · 选中不代表联网' : '出口只读 · 选中不代表联网');
    $('manual-warning').hidden = !canControl || !auto?.enabled || !!auto.paused;
    const candidates = Array.isArray(auto?.candidates) ? auto.candidates : [];
    const cooldownLeft = finite(runtime?.cooldown_remaining) && runtime.cooldown_remaining > 0
      ? ` · 切换冷却剩 ${runtime.cooldown_remaining} 周期` : '';
    const activeChannel = sources?.sources?.find(channel => nodes.some(node => node.id === selected && node.source === channel.id));
    text('egress-current-name', selected ? `${activeChannel ? channelLabel(activeChannel) + ' · ' : ''}${displayOf(selected)}` : '未知');
    text('egress-current-id', selected || '—');
    text('egress-current-mode', !sources || (!canControl && !selected) ? '选择模式未知' : auto
      ? (auto.paused ? '自动 · 已暂停（手动接管）'
        : auto.enabled ? `自动 · ${candidates.length} 个候选 · 首选 ${displayOf(candidates[0]?.node)}` : '手动 · 自动已停用')
      : '手动选择');
    renderDiagnose();
    $('egress-node-list').replaceChildren();
    if (!sources) $('egress-node-list').append(empty('无法读取节点列表'));
    else if (!canControl && !nodes.length) $('egress-node-list').append(empty('只读诊断 · 不读取出口来源'));
    else if (!nodes.length) $('egress-node-list').append(empty('暂无缓存节点；请在通道列表点击「更新订阅」，或使用 nmd source refresh。'));
    else for (const source of (sources.sources || []).slice(0, 32)) {
      const group = make('article', undefined, 'card');
      const heading = make('h2', channelLabel(source));
      heading.append(make('span', connectionLabel(source.kind), 'source-kind'),
        make('span', `${source.node_count} 个节点`, 'muted'));
      group.append(heading);
      for (const node of nodes.filter(item => item.source === source.id)) {
        const active = selected === node.id;
        const row = make('div', undefined, 'node-row' + (active ? ' active' : '') + (canDeploy ? ' with-deployment' : ''));
        const select = make('button', undefined, 'node-select');
        select.type = 'button'; select.dataset.node = node.id; select.disabled = pendingSelect || deploymentBusy() || !canControl;
        if (!$('manual-warning').hidden) select.setAttribute('aria-describedby', 'manual-warning');
        const dot = make('span', undefined, 'node-dot');
        dot.append(statusIcon(active ? 'selected-node' : 'node'));
        select.append(dot, make('span', node.display || node.id, 'node-name'));
        if (active) select.append(make('span', '当前', 'node-current'));
        select.append(make('span', node.id, 'node-id'));
        const delay = make('button', '测速', 'delay-btn');
        delay.type = 'button'; delay.dataset.node = node.id; delay.disabled = pendingDelay.has(node.id) || !canControl;
        const failedDelay = delayResults.has(node.id) && delayResults.get(node.id) === false;
        const result = make('span', pendingDelay.has(node.id) ? '测速中…' : delayResults.has(node.id)
          ? (failedDelay ? '失败' : `${delayResults.get(node.id)} ms`) : '', 'delay-result');
        if (failedDelay) {
          const mark = statusIcon('failure');
          mark.classList.add('delay-fail-mark');
          result.prepend(mark);
        }
        row.append(select);
        if (canDeploy) {
          const apply = make('button', '应用并切换', 'deployment-btn');
          apply.type = 'button'; apply.dataset.applyNode = node.id; apply.disabled = !deploymentReady();
          apply.setAttribute('aria-label', `应用并切换到 ${displayOf(node.id)}`);
          apply.setAttribute('aria-describedby', $('manual-warning').hidden ? 'apply-risk' : 'apply-risk manual-warning');
          row.append(apply);
        }
        row.append(delay, result);
        group.append(row);
      }
      $('egress-node-list').append(group);
    }
    const candidatesText = candidates.length
      ? candidates.map((pin, index) => `候选${index + 1} ${displayOf(pin.node)}${runtime?.target === index ? ' ●当前目标' : ''}`).join(' · ')
      : '';
    const currentPin = Number.isInteger(runtime?.target) ? candidates[runtime.target] : null;
    const stateLead = runtimeStateNames[runtime?.state] || '运行状态未知';
    const enabledLine = [stateLead, currentPin ? `目标 ${displayOf(currentPin.node)}` : '']
      .filter(Boolean).join(' · ') + cooldownLeft;
    text('auto-candidates', candidatesText);
    text('auto-state', !sources ? '通道数据不可用' : !auto ? (canControl ? '自动切换未启用' : '自动策略未知')
      : auto.paused ? '保留候选 · 需点「恢复自动」'
      : auto.enabled ? enabledLine : '已停用');
    text('auto-policy', auto ? `连续失败 ${auto.fail_after} 次切到下一健康候选 · 更高优先候选连续成功 ${auto.recover_after} 次回切 · 切换后冷却 ${auto.cooldown} 周期` : '');
    renderCandidateRows(nodes, auto);
    text('auto-enable', auto?.enabled ? '更新候选列表' : '保存并启用候选');
    $('auto-enable').disabled = !canControl || pendingPolicy;
    $('auto-disable').disabled = !canControl || !auto?.enabled || pendingPolicy;
    $('auto-resume').disabled = !canControl || !auto?.enabled || !auto?.paused || pendingPolicy;
    $('auto-timeline').replaceChildren();
    const events = (snapshot?.auto_events || []).slice(0, 20);
    if (!events.length) $('auto-timeline').append(make('p', '暂无自动切换记录。', 'muted'));
    for (const item of events) {
      const detail = item.detail && typeof item.detail === 'object' ? item.detail : {};
      const where = detail.node ? displayOf(detail.node) : '';
      $('auto-timeline').append(make('p', `${date(item.ts)} · ${autoEventNames[item.kind] || item.kind}${where ? ` · ${where}` : ''}${detail.reason ? ` · ${detail.reason}` : ''}`));
    }
    renderViews(view);
  }
  // A completed write must get a read started after that write. Coalesce
  // writes racing the same poll and discard its older source response.
  let readbackPending = false;
  function refreshAfterWrite() {
    if (busy) { readbackPending = true; return; }
    return refresh();
  }
  async function refresh() {
    if (busy) return;
    busy = true; $('refresh').disabled = true; daemonStatus = null;
    const abort = new AbortController(), timeout = setTimeout(() => abort.abort(), 4000);
    const capabilityRequest = fetch('/api/capabilities', { signal: abort.signal, cache: 'no-store', credentials: 'same-origin' })
      .then(NmdRead.capabilities)
      .then(value => { capabilities = value; })
      .then(() => {
        if (capabilities?.daemon !== true) {
          exitState = null;
          return;
        }
        // Daemon facts come from the root supervisor via the dashboard relay.
        const statusFetch = fetch('/api/daemon/status', { signal: abort.signal, cache: 'no-store', credentials: 'same-origin', headers: { Accept: 'application/json' } })
          .then(response => response.ok ? response.json() : null)
          .then(value => { daemonStatus = value; })
          .catch(() => { daemonStatus = null; });
        // Skip the catalog while a choice is being edited so the poll cannot
        // put the saved server back under the cursor.
        if (exitState?.dirty) return statusFetch;
        // A save bumps exitEpoch so a catalog read that started earlier cannot
        // put the previous server back under the choice that was just written.
        const epoch = exitEpoch;
        const exitFetch = fetch('/api/daemon/exits', { signal: abort.signal, cache: 'no-store', credentials: 'same-origin', headers: { Accept: 'application/json' } })
          .then(response => {
            if (epoch !== exitEpoch || exitState?.dirty) return null;
            if (response.status === 404) {
              exitState = { unsupported: true };
              return null;
            }
            if (!response.ok) throw new Error('failed');
            return response.json();
          })
          .then(data => {
            if (data === null || epoch !== exitEpoch || exitState?.dirty) return;
            if (!data || data.schema_version !== 1 || !Array.isArray(data.nodes)) throw new Error('failed');
            exitState = Object.assign({ unsupported: false, dirty: false, load_error: false }, data);
          })
          .catch(() => {
            if (epoch !== exitEpoch || exitState?.dirty) return;
            const previous = exitState && !exitState.unsupported ? exitState : null;
            exitState = {
              unsupported: false, availability: 'unavailable', reason: 'tailscale_unavailable',
              nodes: previous?.nodes || [], skipped: previous?.skipped || 0,
              configured: previous?.configured || null, config_error: previous?.config_error || null,
              dirty: false, load_error: true,
            };
          });
        return Promise.all([statusFetch, exitFetch]);
      })
      .catch(() => { capabilities = null; });
    const deploymentRequest = capabilityRequest.then(async () => {
      if (!deploymentEnabled() || pendingDeployment) return;
      const epoch = deploymentEpoch;
      let state = null;
      try {
        const response = await fetch('/api/egress/apply', { signal: abort.signal, cache: 'no-store', credentials: 'same-origin' });
        if (response.ok) state = await response.json();
      } catch { /* Wait for the next refresh to observe a result. */ }
      if (epoch !== deploymentEpoch) return;
      deployment = state?.schema_version === 1 ? state : null;
      if (deployment && deployment.status !== 'idle') deploymentNotice = '';
    });
    const sourceRequest = fetch('/api/sources', { signal: abort.signal, cache: 'no-store', credentials: 'same-origin', headers: { Accept: 'application/json' } })
      .then(response => response.ok ? response.json() : null)
      .then(value => { if (!readbackPending) sources = value?.schema_version === 1 && Array.isArray(value.sources) ? value : null; })
      .catch(() => { if (!readbackPending) sources = null; });
    try {
      const response = await fetch('/api/snapshot', { signal: abort.signal, cache: 'no-store', credentials: 'same-origin', headers: { Accept: 'application/json' } });
      const data = await NmdRead.snapshot(response);
      snapshot = data; failure = null;
    } catch (error) { failure = error.name === 'AbortError' ? '读取快照超时。' : '无法读取有效监控快照。'; }
    finally {
      await Promise.all([sourceRequest, deploymentRequest]);
      clearTimeout(timeout);
      busy = false;
      if (readbackPending) {
        readbackPending = false;
        await refresh();
      } else {
        $('refresh').disabled = false;
        render();
      }
    }
  }
  const titles = { overview: '网络概览', probes: '探测明细', incidents: '事件记录', egress: '出口节点', help: '设置与帮助' };
  document.querySelectorAll('[data-jump]').forEach(button => button.addEventListener('click', () => {
    document.querySelector(`[data-page="${button.dataset.jump}"]`).click();
    $('page-title').focus();
    window.scrollTo(0, 0);
  }));
  document.querySelectorAll('[data-page]').forEach(button => button.addEventListener('click', () => {
    document.querySelectorAll('.page').forEach(page => { page.hidden = page.id !== button.dataset.page; });
    document.querySelectorAll('[data-page]').forEach(nav => {
      nav.classList.toggle('active', nav === button);
      if (nav === button) nav.setAttribute('aria-current', 'page'); else nav.removeAttribute('aria-current');
    });
    text('page-title', titles[button.dataset.page]);
    if (button.dataset.page === 'help' && configState && !configState.dirty) loadConfig(true);
  }));
  async function controlSelect(id) {
    if (pendingSelect || deploymentBusy()) return;
    pendingSelect = true; note('正在切换出口…'); render();
    try { await postJSON('/api/egress/select', { node: id }); note('已切换并读回确认。'); }
    catch (error) {
      note(error.message === 'node_not_deployed_apply_first' && !deploymentEnabled()
        ? '节点未部署，请先运行 nmd apply。' : controlErrors[error.message] || '切换失败。');
    }
    finally { pendingSelect = false; await refreshAfterWrite(); }
  }
  async function controlDelay(id) {
    if (pendingDelay.has(id)) return;
    pendingDelay.add(id); note(''); render();
    try { const data = await postJSON('/api/egress/delay', { node: id }); delayResults.set(id, data.delay_ms); }
    catch { delayResults.set(id, false); }
    finally { pendingDelay.delete(id); render(); }
  }
  async function controlDeployment(node = null) {
    if (!deploymentReady()) return;
    deploymentEpoch += 1;
    pendingDeployment = true;
    deploymentNotice = '';
    render();
    try {
      deployment = await postJSON('/api/egress/apply', node ? { node } : {}, 8000, deploymentEnabled);
    } catch (error) {
      deployment = null;
      deploymentNotice = controlErrors[error.message] || '提交结果未知。刷新后查看部署状态。';
    } finally {
      pendingDeployment = false;
      render();
      await refreshAfterWrite();
    }
  }
  $('egress-apply').addEventListener('click', () => controlDeployment());
  $('egress-node-list').addEventListener('click', event => {
    const apply = event.target.closest('[data-apply-node]');
    if (apply) { controlDeployment(apply.dataset.applyNode); return; }
    const delay = event.target.closest('.delay-btn');
    if (delay) { controlDelay(delay.dataset.node); return; }
    const select = event.target.closest('.node-select');
    if (select) controlSelect(select.dataset.node);
  });
  $('channel-kind').addEventListener('change', renderChannels);
  $('channel-add-toggle').addEventListener('click', () => {
    if (!channelManagementEnabled()) return;
    channelFormOpen = !channelFormOpen;
    renderChannels();
  });
  $('channel-add-form').addEventListener('submit', async event => {
    event.preventDefault();
    if (!channelManagementEnabled() || pendingChannel) return;
    const kind = $('channel-kind').value;
    const definition = { kind, display_name: $('channel-name').value };
    if (kind === 'subscription') definition.url = $('channel-url').value;
    else {
      definition.server = $('channel-server').value;
      definition.port = Number($('channel-port').value);
      if ($('channel-username').value) definition.username = $('channel-username').value;
      if ($('channel-password').value) definition.password = $('channel-password').value;
    }
    const body = { id: $('channel-id').value, definition };
    pendingChannel = true; text('channel-action-note', '正在保存私有配置…'); renderChannels();
    try {
      await postJSON('/api/channels', body);
      $('channel-add-form').reset();
      text('channel-action-note', '已保存；未刷新、探测、部署或切换。订阅可在通道行点击「更新订阅」显式刷新。');
    } catch (error) { text('channel-action-note', controlErrors[error.message] || '保存失败，请检查输入后重试。'); }
    finally { pendingChannel = false; await refreshAfterWrite(); }
  });
  $('channel-list').addEventListener('submit', async event => {
    const form = event.target.closest('.channel-rename-form');
    if (!form) return;
    event.preventDefault();
    if (!channelManagementEnabled() || pendingChannel) return;
    const body = { id: form.dataset.channel, display_name: form.elements.display_name.value };
    pendingChannel = true; renderChannels();
    try {
      await postJSON('/api/channels/rename', body); renameDrafts.delete(body.id);
      text('channel-action-note', '已重命名；节点 ID、选择和候选保持不变。');
    } catch (error) { text('channel-action-note', controlErrors[error.message] || '重命名失败。'); }
    finally { pendingChannel = false; await refreshAfterWrite(); }
  });
  async function controlRefresh(id) {
    // Per-channel pending state: a double click cannot start two fetches.
    if (!channelManagementEnabled() || pendingChannel || pendingRefresh.has(id)) return;
    pendingRefresh.add(id); text('channel-action-note', '正在更新订阅…'); renderChannels();
    try {
      await postJSON('/api/channels/refresh', { id }, 30000);
      text('channel-action-note', deploymentEnabled()
        ? '已更新订阅并重写节点缓存。需要部署时，点击「应用配置」。'
        : '已更新订阅并重写节点缓存。需要部署时，在终端运行 nmd apply。');
    } catch (error) { text('channel-action-note', controlErrors[error.message] || '更新订阅失败。'); }
    finally { pendingRefresh.delete(id); await refreshAfterWrite(); }
  }
  $('channel-list').addEventListener('click', event => {
    const refresh = event.target.closest('button[data-refresh]');
    if (refresh) controlRefresh(refresh.dataset.refresh);
  });
  $('auto-candidate-rows').addEventListener('change', event => {
    const select = event.target.closest('select[data-rank]');
    if (!select || candidateDrafts === null) return;
    candidateDrafts[Number(select.dataset.rank)] = select.value;
  });
  $('auto-candidate-rows').addEventListener('click', event => {
    const move = event.target.closest('.candidate-move');
    const remove = event.target.closest('.candidate-remove');
    if (!move && !remove) return;
    if (!controlsEnabled() || pendingPolicy || candidateDrafts === null) return;
    if (move) {
      const rank = Number(move.dataset.rank), other = rank + (move.dataset.move === 'up' ? -1 : 1);
      if (other < 0 || other >= candidateDrafts.length) return;
      [candidateDrafts[rank], candidateDrafts[other]] = [candidateDrafts[other], candidateDrafts[rank]];
    } else if (candidateDrafts.length > 2) {
      candidateDrafts.splice(Number(remove.dataset.rank), 1);
    }
    render();
  });
  $('auto-add-candidate').addEventListener('click', () => {
    if (!controlsEnabled() || pendingPolicy || candidateDrafts === null || candidateDrafts.length >= 8) return;
    candidateDrafts.push('');
    render();
  });
  $('auto-config-form').addEventListener('submit', async event => {
    event.preventDefault();
    if (!controlsEnabled() || pendingPolicy || candidateDrafts === null) return;
    const picked = candidateDrafts.filter(Boolean);
    if (picked.length !== candidateDrafts.length || picked.length < 2 || picked.length > 8
        || new Set(picked).size !== picked.length) {
      note('请按优先级选择 2–8 个互不相同的缓存节点。'); return;
    }
    const updating = Boolean(sources?.auto?.enabled);
    const action = updating ? 'set-candidates' : 'enable';
    pendingPolicy = true; note(updating ? '正在更新候选列表…' : '正在保存并启用策略…'); render();
    try {
      await postJSON('/api/auto', { action, nodes: picked });
      note(updating ? '已更新候选列表；下一周期起按新优先级评估。' : '已启用明确指定的候选列表。');
    } catch (error) { note(controlErrors[error.message] || '策略保存失败。'); }
    finally { pendingPolicy = false; candidateDrafts = null; await refreshAfterWrite(); }
  });
  const autoActions = [
    ['auto-disable', () => ({ action: 'disable' })],
    ['auto-resume', () => ({ action: 'resume' })]
  ];
  for (const [id, build] of autoActions) {
    $(id).addEventListener('click', async () => {
      if (!controlsEnabled() || pendingPolicy) return;
      pendingPolicy = true; note('正在执行…'); render();
      try { await postJSON('/api/auto', build()); note('已执行。'); }
      catch (error) { note(controlErrors[error.message] || '操作失败。'); }
      finally { pendingPolicy = false; await refreshAfterWrite(); }
    });
  }
  $('config-probe-add').addEventListener('click', () => {
    if (!configManagementEnabled() || pendingConfig || !configState?.config) return;
    const box = $('config-probe-list');
    if (box.querySelectorAll('.probe-row').length >= 16) return;
    if (!box.querySelector('.probe-row')) box.replaceChildren();
    box.append(buildProbeRow({}));
    markConfigDirty();
  });
  $('config-probe-list').addEventListener('input', event => {
    if (configState && event.target.closest('.probe-row')) markConfigDirty();
  });
  $('config-probe-list').addEventListener('change', event => {
    const row = event.target.closest('.probe-row');
    if (!row || !configState) return;
    if (event.target.name === 'path' || event.target.name === 'type') syncProxyField(row);
    markConfigDirty();
  });
  $('config-probe-list').addEventListener('click', event => {
    const remove = event.target.closest('.probe-remove');
    if (!remove || !configState || pendingConfig) return;
    remove.closest('.probe-row').remove();
    markConfigDirty();
  });
  $('monitor-config-fields').addEventListener('input', () => {
    if (configState) markConfigDirty();
  });
  $('monitor-config-form').addEventListener('submit', async event => {
    event.preventDefault();
    if (!configManagementEnabled() || pendingConfig || !configState?.config) return;
    pendingConfig = true; text('config-note', '正在保存配置…'); renderConfig();
    try {
      const data = await postJSON('/api/config', { config: gatherConfig() }, 8000, configManagementEnabled);
      configState = { path: data?.config_path || configState.path, exists: true,
                      config: data?.config || gatherConfig(), dirty: false };
      text('config-note', '已保存；未启动或重启任何采集。改动在下次显式运行 nmd monitor run 时生效。');
    } catch (error) {
      text('config-note', configErrors[error.message] || '保存失败，请检查输入后重试。');
    } finally {
      pendingConfig = false; renderConfig();
    }
  });
  $('takeover-exit-form').addEventListener('change', event => {
    if (!exitState || event.target.name !== 'takeover-exit') return;
    exitState.dirty = true;
    syncExitChoice();
  });
  $('takeover-exit-form').addEventListener('input', event => {
    if (!exitState) return;
    if (event.target.id === 'takeover-exit-port' || event.target.id === 'takeover-exit-server' || event.target.id === 'takeover-exit-name') {
      exitState.dirty = true;
    }
  });
  $('takeover-exit-form').addEventListener('submit', async event => {
    event.preventDefault();
    if (pendingExit || !exitReady()) return;
    const body = collectExitBody();
    if (!body) {
      text('takeover-exit-note', '请填写 Tailnet 地址和 1–65535 的端口。通告节点不含 SOCKS 端口。');
      return;
    }
    pendingExit = true;
    text('takeover-exit-note', '正在保存接管出口…');
    renderTakeoverExit();
    try {
      const data = await postJSON('/api/daemon/takeover/exit', body, 8000, exitReady);
      exitEpoch += 1;
      if (exitState && data?.inputs) {
        exitState.configured = data.inputs;
        exitState.config_error = null;
        exitState.dirty = false;
      }
      text('takeover-exit-note', '已写入 daemon.json。正在进行的接管不会改道；下次启动使用这个 SOCKS 目标。没有启动接管，也没有改开机策略。');
    } catch (error) {
      text('takeover-exit-note', exitErrors[error.message] || '保存失败，请检查地址和端口。');
    } finally {
      pendingExit = false;
      await refreshAfterWrite();
    }
  });
  $('daemon-stop').addEventListener('click', async () => {
    if (capabilities?.daemon !== true) return;
    $('daemon-stop').disabled = true;
    try {
      await postJSON('/api/daemon/takeover/stop', {}, 8000, () => capabilities?.daemon === true);
      daemonStatus = null;
    } catch (error) {
      text('daemon-detail', '停止请求失败；可稍后重试或使用 sudo nmd macos daemon stop。');
    } finally {
      await refreshAfterWrite();
    }
  });
  $('refresh').addEventListener('click', refresh);
  document.addEventListener('visibilitychange', () => { if (!document.hidden) refresh(); });
  text('timezone', `浏览器时区：${Intl.DateTimeFormat().resolvedOptions().timeZone}`);
  render(); refresh();
  setInterval(() => { if (!document.hidden) refresh(); }, 5000);
})();

})();
