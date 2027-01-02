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
"use strict";var NmdRead=(()=>{var Uo=Object.defineProperty;var kl=Object.getOwnPropertyDescriptor;var Al=Object.getOwnPropertyNames;var Nl=Object.prototype.hasOwnProperty;var da=e=>{throw TypeError(e)};var Rl=(e,t,r)=>t in e?Uo(e,t,{enumerable:!0,configurable:!0,writable:!0,value:r}):e[t]=r;var Cl=(e,t)=>{for(var r in t)Uo(e,r,{get:t[r],enumerable:!0})},Ol=(e,t,r,n)=>{if(t&&typeof t=="object"||typeof t=="function")for(let o of Al(t))!Nl.call(e,o)&&o!==r&&Uo(e,o,{get:()=>t[o],enumerable:!(n=kl(t,o))||n.enumerable});return e};var Dl=e=>Ol(Uo({},"__esModule",{value:!0}),e);var P=(e,t,r)=>Rl(e,typeof t!="symbol"?t+"":t,r),ji=(e,t,r)=>t.has(e)||da("Cannot "+r);var l=(e,t,r)=>(ji(e,t,"read from private field"),r?r.call(e):t.get(e)),B=(e,t,r)=>t.has(e)?da("Cannot add the same private member more than once"):t instanceof WeakSet?t.add(e):t.set(e,r),Y=(e,t,r,n)=>(ji(e,t,"write to private field"),n?n.call(e,r):t.set(e,r),r),S=(e,t,r)=>(ji(e,t,"access private method"),r);var Wc={};Cl(Wc,{capabilities:()=>pl,date:()=>rt,finite:()=>_e,installTheme:()=>wl,mountViews:()=>jc,overview:()=>xl,postJSON:()=>ml,snapshot:()=>vl});var g=!1;var cr=Array.isArray,pa=Array.prototype.indexOf,_r=Array.prototype.includes,En=Array.from,Wi=Object.keys,he=Object.defineProperty,ze=Object.getOwnPropertyDescriptor,Ki=Object.getOwnPropertyDescriptors,Xi=Object.prototype,va=Array.prototype,Qr=Object.getPrototypeOf,Zi=Object.isExtensible;var Ge=()=>{};function zo(e){for(var t=0;t<e.length;t++)e[t]()}function Go(){var e,t,r=new Promise((n,o)=>{e=n,t=o});return{promise:r,resolve:e,reject:t}}function Ji(e,t){if(Array.isArray(e))return e;if(t===void 0)return Array.from(e);if(!(Symbol.iterator in Object(e))){let n=Math.min(t,e.length);return Array.from({length:n},(o,i)=>e[i])}let r=[];for(let n of e)if(r.push(n),r.length===t)break;return r}var je=Symbol("$state"),jo=Symbol("component"),ro=Symbol("legacy props"),Wo=Symbol("proxy path"),Qi=Symbol("attributes"),no=Symbol("class"),es=Symbol("style"),oo=Symbol("text");var ts=Symbol("hmr anchor"),$n=new class extends Error{constructor(){super(...arguments);P(this,"name","StaleReactionError");P(this,"message","The reaction that called `getAbortSignal()` was re-run or destroyed")}},rs=!!globalThis.document?.contentType&&globalThis.document.contentType.includes("xml"),io=1,Or=3,nt=8,Ko=11,ma={fragment:Ko,element:io,text:Or,comment:nt};var xt={};var re=Symbol("uninitialized"),Rt=Symbol("filename");var Xo="http://www.w3.org/1999/xhtml",Tn="http://www.w3.org/2000/svg",Zo="http://www.w3.org/1998/Math/MathML";var Dr="font-weight: bold",Mr="font-weight: normal";function ha(e){g?console.warn("%c[svelte] await_reactivity_loss\n%cDetected reactivity loss when reading `".concat(e,"`. This happens when state is read in an async function after an earlier `await`\nhttps://svelte.dev/e/await_reactivity_loss"),Dr,Mr):console.warn("https://svelte.dev/e/await_reactivity_loss")}function ga(e,t){g?console.warn("%c[svelte] await_waterfall\n%cAn async derived, `".concat(e,"` (").concat(t,") was not read immediately after it resolved. This often indicates an unnecessary waterfall, which can slow down your app\nhttps://svelte.dev/e/await_waterfall"),Dr,Mr):console.warn("https://svelte.dev/e/await_waterfall")}function wa(){g?console.warn("%c[svelte] derived_inert\n%cReading a derived belonging to a now-destroyed effect may result in stale values\nhttps://svelte.dev/e/derived_inert",Dr,Mr):console.warn("https://svelte.dev/e/derived_inert")}function xa(){g?console.warn("%c[svelte] flush_sync_ignored\n%cIn Svelte 6, `flushSync` will be a no-op while updates are being processed. Its callback will still run, but pending updates will not be flushed by this call. Using the `experimental.async` flag opts into this behaviour today\nhttps://svelte.dev/e/flush_sync_ignored",Dr,Mr):console.warn("https://svelte.dev/e/flush_sync_ignored")}function en(e){g?console.warn("%c[svelte] hydration_mismatch\n%c".concat(e?"Hydration failed because the initial UI does not match what was rendered on the server. The error occurred near ".concat(e):"Hydration failed because the initial UI does not match what was rendered on the server","\nhttps://svelte.dev/e/hydration_mismatch"),Dr,Mr):console.warn("https://svelte.dev/e/hydration_mismatch")}function ya(){g?console.warn("%c[svelte] lifecycle_double_unmount\n%cTried to unmount a component that was not mounted\nhttps://svelte.dev/e/lifecycle_double_unmount",Dr,Mr):console.warn("https://svelte.dev/e/lifecycle_double_unmount")}function Jo(e){g?console.warn("%c[svelte] state_proxy_equality_mismatch\n%cReactive `$state(...)` proxies and the values they proxy have different identities. Because of this, comparisons with `".concat(e,"` will produce unexpected results\nhttps://svelte.dev/e/state_proxy_equality_mismatch"),Dr,Mr):console.warn("https://svelte.dev/e/state_proxy_equality_mismatch")}function ba(){g?console.warn("%c[svelte] svelte_boundary_reset_noop\n%cA `<svelte:boundary>` `reset` function only resets the boundary the first time it is called\nhttps://svelte.dev/e/svelte_boundary_reset_noop",Dr,Mr):console.warn("https://svelte.dev/e/svelte_boundary_reset_noop")}var N=!1;function le(e){N=e}var O;function X(e){if(e===null)throw en(),xt;return O=e}function We(){return X(Ee(O))}function V(e){if(N){if(Ee(O)!==null)throw en(),xt;O=e}}function An(e=1){if(N){for(var t=e,r=O;t--;)r=Ee(r);O=r}}function tr(e=!0){for(var t=0,r=O;;){if(ge(r)===nt){var n=ot(r)??"";if(n==="]"){if(t===0)return r;t-=1}else(n==="["||n==="[!"||n.startsWith("[?")||n[0]==="["&&!isNaN(Number(n.slice(1))))&&(t+=1)}var o=Ee(r);e&&dr(r),r=o}}function tn(e){if(!e||ge(e)!==nt)throw en(),xt;return ot(e)??""}function ei(e){return e===this.v}function ao(e,t){return e!=e?t==t:e!==t||e!==null&&typeof e=="object"||typeof e=="function"}function ti(e){return!ao(e,this.v)}function Ea(e){if(g){let t=new Error("invariant_violation\nAn invariant violation occurred, meaning Svelte's internal assumptions were flawed. This is a bug in Svelte, not your app \u2014 please open an issue at https://github.com/sveltejs/svelte, citing the following message: \"".concat(e,'"\nhttps://svelte.dev/e/invariant_violation'));throw t.name="Svelte error",t}else throw new Error("https://svelte.dev/e/invariant_violation")}function Ta(e){if(g){let t=new Error("custom_renderer_unsupported_operation\n`".concat(e,"` is not supported when rendering with a custom renderer\nhttps://svelte.dev/e/custom_renderer_unsupported_operation"));throw t.name="Svelte error",t}else throw new Error("https://svelte.dev/e/custom_renderer_unsupported_operation")}function Sa(){if(g){let e=new Error("derived_references_self\nA derived value cannot reference itself recursively\nhttps://svelte.dev/e/derived_references_self");throw e.name="Svelte error",e}else throw new Error("https://svelte.dev/e/derived_references_self")}function ns(e,t,r){if(g){let n=new Error("each_key_duplicate\n".concat(r?"Keyed each block has duplicate key `".concat(r,"` at indexes ").concat(e," and ").concat(t):"Keyed each block has duplicate key at indexes ".concat(e," and ").concat(t),"\nhttps://svelte.dev/e/each_key_duplicate"));throw n.name="Svelte error",n}else throw new Error("https://svelte.dev/e/each_key_duplicate")}function ka(e,t,r){if(g){let n=new Error("each_key_volatile\nKeyed each block has key that is not idempotent \u2014 the key for item at index ".concat(e," was `").concat(t,"` but is now `").concat(r,"`. Keys must be the same each time for a given item\nhttps://svelte.dev/e/each_key_volatile"));throw n.name="Svelte error",n}else throw new Error("https://svelte.dev/e/each_key_volatile")}function Aa(){if(g){let e=new Error("effect_update_depth_exceeded\nMaximum update depth exceeded. This typically indicates that an effect reads and writes the same piece of state\nhttps://svelte.dev/e/effect_update_depth_exceeded");throw e.name="Svelte error",e}else throw new Error("https://svelte.dev/e/effect_update_depth_exceeded")}function Na(){if(g){let e=new Error("hydration_failed\nFailed to hydrate the application\nhttps://svelte.dev/e/hydration_failed");throw e.name="Svelte error",e}else throw new Error("https://svelte.dev/e/hydration_failed")}function os(){if(g){let e=new Error("invalid_bundler_config\nSvelte's DOM operations have not been initialized. This can happen if a bundler incorrectly removes side-effect-only imports. Check the `sideEffects` setting in your package.json\nhttps://svelte.dev/e/invalid_bundler_config");throw e.name="Svelte error",e}else throw new Error("https://svelte.dev/e/invalid_bundler_config")}function Ra(e){if(g){let t=new Error("props_invalid_value\nCannot do `bind:".concat(e,"={undefined}` when `").concat(e,"` has a fallback value\nhttps://svelte.dev/e/props_invalid_value"));throw t.name="Svelte error",t}else throw new Error("https://svelte.dev/e/props_invalid_value")}function Ca(e){if(g){let t=new Error("rune_outside_svelte\nThe `".concat(e,"` rune is only available inside `.svelte` and `.svelte.js/ts` files\nhttps://svelte.dev/e/rune_outside_svelte"));throw t.name="Svelte error",t}else throw new Error("https://svelte.dev/e/rune_outside_svelte")}function Oa(){if(g){let e=new Error("state_descriptors_fixed\nProperty descriptors defined on `$state` objects must contain `value` and always be `enumerable`, `configurable` and `writable`.\nhttps://svelte.dev/e/state_descriptors_fixed");throw e.name="Svelte error",e}else throw new Error("https://svelte.dev/e/state_descriptors_fixed")}function Da(){if(g){let e=new Error("state_prototype_fixed\nCannot set prototype of `$state` object\nhttps://svelte.dev/e/state_prototype_fixed");throw e.name="Svelte error",e}else throw new Error("https://svelte.dev/e/state_prototype_fixed")}function Ma(){if(g){let e=new Error("state_unsafe_mutation\nUpdating state inside `$derived(...)`, `$inspect(...)` or a template expression is forbidden. If the value should not be reactive, declare it without `$state`\nhttps://svelte.dev/e/state_unsafe_mutation");throw e.name="Svelte error",e}else throw new Error("https://svelte.dev/e/state_unsafe_mutation")}function Ia(){if(g){let e=new Error("svelte_boundary_reset_onerror\nA `<svelte:boundary>` `reset` function cannot be called while an error is still being handled\nhttps://svelte.dev/e/svelte_boundary_reset_onerror");throw e.name="Svelte error",e}else throw new Error("https://svelte.dev/e/svelte_boundary_reset_onerror")}var D=!1,Ir=!1,Pt=!1,G=!1;var rn=[];function Fa(){var e=rn;rn=[],zo(e)}function Ye(e){if(rn.length===0&&!nn){var t=rn;queueMicrotask(()=>{t===rn&&Fa()})}rn.push(e)}function Pa(){for(;rn.length>0;)Fa()}var Il=-7169;function ue(e,t){e.f=e.f&Il|t}function Lr(e){(e.f&512)!==0||e.edges===null?ue(e,1024):ue(e,4096)}function Bt(e){let t=new Error,r=Ll();return r.length===0?null:(r.unshift("\n"),he(t,"stack",{value:r.join("\n")}),he(t,"name",{value:e}),t)}function Ll(){let e=Error.stackTraceLimit;Error.stackTraceLimit=1/0;let t=new Error().stack;if(Error.stackTraceLimit=e,!t)return[];let r=t.split("\n"),n=[];for(let o=0;o<r.length;o++){let i=r[o],s=i.replaceAll("\\","/");if(i.trim()!=="Error"){if(i.includes("validate_each_keys"))return[];s.includes("svelte/src/internal")||s.includes("node_modules/.vite")||n.push(i)}}return n}function fo(e,t){if(!g)throw new Error("invariant(...) was not guarded by if (DEV)");e||Ea(t)}var W=null;function pr(e){W=e}var Yt=null;function Nn(e){Yt=e}var Vt=null;function ri(e){Vt=e}function yt(e,t=!1,r){W={p:W,i:!1,c:null,e:null,s:e,x:null,r:A,l:Ir&&!t?{s:null,u:null,$:[]}:null},g&&(W.function=r,Vt=r)}function bt(e){var t=W,r=t.e;if(r!==null){t.e=null;for(var n of r)Ya(n)}return e!==void 0&&(t.x=e),t.i=!0,W=t.p,g&&(Vt=W?.function??null),ni(e)}function ni(e={}){return he(e,jo,{value:!0}),e}function Ht(){return!Ir||W!==null&&W.l===null}var $=null;function is(e){$=e}var ii=0,oi=[];function Oe(e){var t=$;return $=e,ii+=1,N&&e!==null&&(le(!1),oi.push(ii)),t}function De(e){oi[oi.length-1]===ii&&(oi.pop(),le(!0)),ii-=1,$=e}function si(e,t,r,n){var o=A,i=t.map(Ht()?Fr:on);if(g&&i.forEach((c,_)=>{c.label=t[_].toString().replace("() => ","").replaceAll("$.eager(() => ","$state.eager(").replace(/\$\.get\((.+?)\)/g,(p,h)=>h)}),!D){n(i);return}var s=e.filter(c=>!c.settled);if(s.length>0){var a=Va(),f=ss(),u=s.length===1?s[0].promise:Promise.all(s.map(c=>c.promise));u.then(()=>{if((o.f&16384)===0){a(s[0].run.get_batch());try{m()}catch(c){it(c,o)}lo()}}).finally(f)}else m();function m(){if(!e.some(p=>p.failed)){if(r.length===0){n(i);return}var c=r.map(p=>Ha(p)),_=null;at(()=>{for(var p of c)if(qa(p)){v(p);return}_!==null?R.revalidate_branch(_):_=pe(()=>{try{n([...i,...c])}catch(h){it(h,o)}})},65536)}}}function Va(){var e=A,t=C,r=W,n=R,o=G?$:null;if(g)var i=Yt;return function(a=n){Ne(e),Se(t),pr(r),G&&is(o),a!==null&&(e.f&16384)===0&&Ke(a).activate(),g&&(as(null),Nn(i))}}var Fl=!1;function lo(e=!0){Fl=!1,Ne(null),Se(null),pr(null),G&&is(null),e&&R?.deactivate(),g&&(as(null),Nn(null))}var ai=null;function ss(){var e=A,t=e.b,r=Ke(R);return r.increment(e),t?.update_effect_pending(1),()=>{t?.update_effect_pending(-1),Ke(r).decrement(e)}}function Ke(e){for(;e.merged!==null;)e=e.merged;return e}function Ua(e){return"{".concat(e.toString().replace(/^async \(\) => /,"").replace(/^\(/,"").replace(/\$\.get\((.+?)\)/g,(t,r)=>r).replace(/\$\.track_reactivity_loss\((.+?)\)\(\)/g,(t,r)=>r).replace(/\)$/,""),"}")}var mt=null;function as(e){mt=e}var co=new Set;function Fr(e){var t=2050;A!==null&&(A.f|=524288);let r={ctx:W,deps:null,dv:null,edges:null,effects:null,equals:ei,f:t,fn:e,reactions:null,rv:0,v:re,wv:0,parent:A,ac:null};return g&&Pt&&(r.created=Bt("created at")),r}var Ut=Symbol("obsolete");function Ha(e,t,r,n){var o=ht(re);o.f|=4194304,g&&(o.label=t??Ua(e));var i=new Set,s=ai,a=s&&R,f=s&&[];function u(m=!1){var c=f;if(c!==null){f=m?null:[],m&&(a=null);for(let _ of c)_()}}return fs(()=>{var m=A;g&&(mt={effect:m,effect_deps:new Set,warned:!1});var c=Go();try{var _=e();if(_===re)return;var p=Promise.resolve(_),h=dt?.signal;p.then(E=>{lo(),h?.aborted||c.resolve(E)},E=>{lo(),!(h?.aborted||E===$n&&s===null)&&c.reject(E===$n?Ut:E)})}catch(E){c.reject(E)}if(g){if(mt){if(m.deps!==null)for(let E=0;E<_t;E+=1)mt.effect_deps.add(m.deps[E]);if(ae!==null)for(let E=0;E<ae.length;E+=1)mt.effect_deps.add(ae[E])}mt=null}var x=R,d=ss();x.async_deriveds.get(m)?.reject(Ut),i.add(c),x.async_deriveds.set(m,c);let w=(E,T=void 0)=>{if(g&&(fo(oe===null,"Batch is currently active"),mt=null),f!==null&&T!==Ut&&(a??(a=x),Ke(x)!==Ke(a))){f.push(()=>{var b=(m.f&16384)!==0||(x.linked?x.async_deriveds.get(m)!==c:!Ke(x).linked);w(E,b?Ut:T)});return}if(d(),i.delete(c),T){if(f!==null&&a!==null&&(i.size>0||T===Ut)&&Ke(a)===Ke(x)&&Ke(x).async_deriveds.get(m)===c){a=null,u();return}else if(T===Ut)return}var y=o.equals(E)&&!T&&(o.f&8388608)===0;Ke(x).capture(o,T??E,y,!!T),s!==null&&(s.switch(x),s.continued.push(()=>u(!0)),s=null),n?.(T),n=void 0,g&&r!==void 0&&!o.equals(E)&&(co.add(o),setTimeout(()=>{co.has(o)&&(m.f&16384)===0&&(ga(o.label,r),co.delete(o))}))};c.promise.then(w,E=>w(null,E||"unknown"))}),Ie(()=>{n?.(Ut),n=void 0;for(let m of i)m.reject(Ut);f!==null&&queueMicrotask(()=>u(!0))}),o}function qa(e){return(L?.get(e)??e).v===re}function xe(e){let t=Fr(e);return D||li(t),t}function on(e){let t=Fr(e);return t.equals=ti,t}function Pl(e){var t=e.effects;if(t!==null){e.effects=null;for(var r=0;r<t.length;r+=1)me(t[r])}}var ls=[];function On(e){var t=A,r=e.parent;if(!ct&&r!==null&&e.v!==re&&(r.f&24576)!==0)return wa(),Lr(e),e.v;g&&_r.call(ls,e)&&Sa(),Ne(r);var n=vr;g&&(us(new Set),ls.push(e));try{return Pl(e),_s(e)}finally{Ne(t),g&&(us(n),ls.pop())}}function Dn(e){var t=e;if(Pr(t)){var r=oe?.records,n=r?.get(t);n!==void 0&&_o(n.deps,n.dv)?(r.delete(t),ci(t,n)):On(t)}}function Mn(e){var t=ut,r=t.get(e);if(r!==void 0||ft!==null&&(e.f&512)===0&&(r=Ga(e),r!==void 0))return r;var n=In,o=oe,i=L.get(e),s=i??e,a=i===void 0?(e.f&67108864)!==0:i.assigned,f=o.get_record(e);return a&&!ui((f??e).deps,s.wv)?r=s:f!==void 0&&_o(f.deps,f.dv)?r=f:i===void 0&&!a&&e.dv!==null&&_o(e.deps,e.dv)?r=e:(On(e),r=o.records?.get(e)??e),(e.f&512)!==0?t.set(e,r):ft!==null&&ja(e,r,n),r}function za(e){if(e.effects!==null)for(let t of e.effects)(t.teardown||(t.f&134217728)!==0)&&(t.teardown?.(),vo(t),t.fn!==null&&(t.teardown=Ge),mo(t),po(t))}function cs(e){if(e.effects!==null)for(let t of e.effects)t.teardown&&t.fn!==null&&or(t)}var Le=null,sn=null,R=null,_i=null,ce=null;function yi(e){ce=e}function xo(e){var t=ce={reverted_values:new Map(ce?.reverted_values),derived_cache:new Map,parent:ce};for(let[r,n]of e??[])t.reverted_values.set(r,n);return t}function Ts(e){for(var t=ce;t!==null;t=t.parent)t.reverted_values.delete(e),t.derived_cache.clear()}var L=null,ut=null,oe=null,ps=null,di=new Set,Yr=new Set,nn=!1,un=null,go=null,Wa=0,wo=new Set,an=null,ds=0,Yl=1,pi=null,Ka=0,vs=[],gi=[];function Ja(e){for(let t=gi.length-1;t>=0;t--)e.wv>=gi[t]&&vs[t].push(e)}var yo,bo,Ze,Gt,Fn,jt,Je,hr,Br,Eo,ln,k,ms,Ln,Qa,hs,ef,gs,tf,rf,ws,xs,mi,zt,nf,ys,hi,bs,of,ho,wi=class wi{constructor(){B(this,k);P(this,"id",Yl++);P(this,"started",!1);P(this,"linked",!0);P(this,"prev",null);P(this,"next",null);P(this,"async_deriveds",new Map);P(this,"current",new Map);P(this,"previous",new Map);P(this,"records",null);P(this,"folded",[]);B(this,yo,null);B(this,bo,null);B(this,Ze,new Map);B(this,Gt,[]);B(this,Fn,null);B(this,jt,new Map);B(this,Je,[]);B(this,hr,new Set);B(this,Br,new Set);P(this,"is_fork",!1);P(this,"merged",null);P(this,"merge_requests",new Set);B(this,Eo,!1);B(this,ln,!1);sn===null?Le=sn=this:(sn.next=this,this.prev=sn),sn=this}is_skipped(t){for(var r=t;r!==null;r=r.parent)if(S(this,k,Ln).call(this,r))return!0;return!1}is_blocked_by(t,r=null){if(!D)return!1;for(var n=t;n!==null&&n!==r;n=n.parent)if(S(this,k,Ln).call(this,n)||(n.f&16512)===128&&n.b.is_pending)return!1;return n===r}is_boundary_ready(t){if(!D)return!0;for(var r=t;r!==null;r=r.parent)if((r.f&24576)!==0||S(this,k,Ln).call(this,r))return!1;for(var n=Le;n!==null;n=n.next)if(!(n!==this&&!l(n,Eo))){for(let o of l(n,Ze).keys())if(this.is_blocked_by(o,t))return!1}return!0}skip_effect(t){l(this,hr).add(t),l(this,Br).delete(t)}unskip_effect(t){(l(this,hr).delete(t)||!l(this,Br).has(t)&&((t.f&33554432)!==0||this.folded.some(r=>l(r,hr).has(t))))&&this.revalidate_branch(t),l(this,Br).add(t)}get has_skipped_branches(){return l(this,hr).size>0}unskip_new_effect(t){l(this,Br).add(t)}revalidate_branch(t){for(var r=t.first;r!==null;r=r.next){var n=r.f;(n&24576)===0&&!S(this,k,Ln).call(this,r)&&((n&131168)===0&&r.fn!==null&&this.schedule(r,4096),this.revalidate_branch(r))}}capture(t,r,n,o=!1,i=null){var s=this.previous.get(t),a=Ul(this,t);s===void 0&&(s=a?.previous.get(t),s===void 0&&(t.v!==re||(t.f&4194306)===0)&&(s={v:t.v,wv:t.wv,e:(t.f&8388608)!==0,assigned:(t.f&67108864)!==0}),s!==void 0&&this.previous.set(t,s)),ct?Ts(t):s!==void 0&&(ce?.reverted_values.set(t,s),ce?.derived_cache.clear());var f={v:r,wv:n?t.wv:So(),e:o,assigned:(t.f&2)!==0,async:(t.f&4194304)!==0};this.current.set(t,f),vi&&(fn??(fn=new Set)).add(t),L?.set(t,f),n&&To(),ut?.delete(t),!this.is_fork&&a!==null&&a.previous.set(t,f),!this.is_fork&&!n&&a===null&&zl(t,f),n||(an=null,ds=0,this.mark(t,2048,i),an=null,$s&&vr.size>0&&bi===0&&Ss())}deactivate(){R=_i=L=ut=oe=null}flush(){var r;var t=xo(this.previous);try{if(S(this,k,hs).call(this),di.size>0)for(let n of di)di.delete(n),n.linked&&!l(n,ln)&&S(r=n,k,hs).call(r)}finally{if(Wa=0,ps=null,un=null,go=null,ce=t.parent,this.deactivate(),g){for(let n of wo)n.updated=null;wo.clear()}}}discard(){S(this,k,ys).call(this,l(this,bo));for(let t of this.async_deriveds.values())t.reject(Ut);S(this,k,ho).call(this),l(this,Fn)?.resolve()}commit_writes(){D&&(Y(this,Eo,!0),S(this,k,nf).call(this),this.linked&&this.prev!==null&&S(this,k,of).call(this))}increment(t){if(D){var r=l(this,Ze).get(t)??0;l(this,Ze).set(t,r+1)}}decrement(t){D&&(l(this,Gt).push(t),!l(this,ln)&&(Y(this,ln,!0),Ye(()=>{Y(this,ln,!1),this.linked&&this.flush()})))}oncommit(t){(l(this,yo)??Y(this,yo,new Map)).set(t,wr?.size?wr:null)}ondiscard(t){(l(this,bo)??Y(this,bo,new Map)).set(t,wr?.size?wr:null)}settled(){return(l(this,Fn)??Y(this,Fn,Go())).promise}static ensure(){if(R===null){let t=R=new wi;_i===null&&!nn&&Ye(()=>{t.started||t.flush()})}return R}activate(){var t;if(R=this,oe=this,pi!==this.id&&(pi=null),!D){L=ut=null;return}if(this.folded=[],!this.is_fork&&this.prev===null&&this.next===null){L=ut=null;return}L=new Map(this.current),ut=new Map;for(let r=Le;r!==null;r=r.next)if(!(r===this||r.is_fork))if(r.id<this.id&&S(t=r,k,ws).call(t,this))this.folded.push(r);else for(let[n,o]of r.previous)!L.has(n)&&((n.f&2)!==0||!n.equals(o.v))&&L.set(n,o)}get_record(t){for(var r=this.records?.get(t),n=this.folded.length;r===void 0&&n--;)r=this.folded[n].records?.get(t);return r}mark(t,r,n=null){var o=t.reactions;if(o!==null){var i=Ht(),s=o.length;if(ds+=s,ds>1e5&&an===null&&(an=new Set),an!==null){if(an.has(t))return;an.add(t)}for(var a=0;a<s;a++){var f=o[a],u=f.f;if(!(!i&&f===A)){var m=(u&2048)===0;if($s&&(u&131072)!==0)this.is_fork||(m&&ue(f,r),vr.add(f));else if((u&2)!==0){m&&ue(f,r);var c=f;ut?.delete(c),this.mark(c,4096,n)}else if(m){var _=f;(u&16)!==0&&mr!==null&&(ue(_,r),mr.add(_)),n!==null?(ue(_,r),n.push(_)):this.schedule(_,r)}}}}}schedule(t,r){if(ps=t,_i===this||!this.started&&!this.is_fork&&t===C){S(this,k,hi).call(this,t,r);return}if(!this.started&&!this.is_fork&&this.prev===null&&this.next===null&&oe===null){S(this,k,hi).call(this,t,r);return}(t.f&2097152)===0&&(r=4096),S(this,k,mi).call(this,t,r)}};yo=new WeakMap,bo=new WeakMap,Ze=new WeakMap,Gt=new WeakMap,Fn=new WeakMap,jt=new WeakMap,Je=new WeakMap,hr=new WeakMap,Br=new WeakMap,Eo=new WeakMap,ln=new WeakMap,k=new WeakSet,ms=function(){if(!D)return!1;if(this.is_fork)return!0;for(let t of l(this,Ze).keys())if(this.is_blocked_by(t))return!0;return!1},Ln=function(t){return l(this,hr).has(t)||(t.f&33554432)!==0&&!l(this,Br).has(t)},Qa=function(t){var r=[];for(let s of l(this,Je))if(!((s.f&24576)!==0||(s.f&6144)===0)){for(var n=s,o=!1;n.parent!==null;){n=n.parent;var i=n.f;if((i&96)!==0){if(n.wv===t){o=!0;break}n.wv=t}}o||r.push(n)}return Y(this,Je,[]),r},hs=function(){var r;for(var t=this;t!==null;)t=S(r=t,k,ef).call(r)},ef=function(){var E,T;if(R=_i=this,l(this,Gt).length>0){for(let y of l(this,Gt)){var t=l(this,Ze).get(y)??0;t<=1?l(this,Ze).delete(y):l(this,Ze).set(y,t-1)}l(this,Gt).length=0}if(ce?.derived_cache.clear(),D&&this.started&&pi!==this.id&&S(this,k,gs).call(this,this.current.keys()),this.started=!0,pi=this.id,l(this,jt).size>0){for(let[y,b]of l(this,jt))S(this,k,hi).call(this,y,b);l(this,jt).clear()}if(g)for(let y of this.current.keys())wo.add(y);this.activate();for(var r=un=[],n=[],o=go=[],i=Ka+1;l(this,Je).length>0;){Wa++>1e3&&(S(this,k,ho).call(this),Hl());var s=++Ka,a=S(this,k,Qa).call(this,s);vs.push(a),gi.push(s);try{for(let y=0;y<a.length;y++){var f=a[y];(f.f&16384)===0&&S(this,k,tf).call(this,f,r,n,s)}}catch(y){let b=S(this,k,ms).call(this);if(b)S(this,k,zt).call(this,n),S(this,k,zt).call(this,r),S(this,k,zt).call(this,l(this,Je)),S(this,k,zt).call(this,o);else{for(let M of l(this,Je))ue(M,1024);for(let M of o)ue(M,1024)}Y(this,Je,[]);for(let M of a)Es(M,0);throw b||this.discard(),y}finally{vs.pop(),gi.pop()}if(l(this,Je).length>0){for(let y of n)l(this,Je).push(y);for(let y of r)l(this,Je).push(y);n.length=0,r.length=0}}if(R=null,o.length>0){var u=wi.ensure();for(let y of o)(y.f&1024)===0&&u.schedule(y,4096)}if(un=null,go=null,this.merge_requests.size>0){let y=Array.from(this.merge_requests,Ke).filter(b=>b!==this&&b.linked&&!b.is_fork).sort((b,M)=>b.id-M.id);if(this.merge_requests.clear(),y.length>0){S(this,k,zt).call(this,n),S(this,k,zt).call(this,r);for(var m=this,c=y.length;c--;){var _=y[c];_!==m&&(S(E=_,k,xs).call(E,m),m=_)}return m}}if(S(this,k,ms).call(this)){S(this,k,zt).call(this,n),S(this,k,zt).call(this,r);for(let y of l(this,hr))Es(y,i);return o.length>0?R:null}let p=S(this,k,rf).call(this);if(p)return S(this,k,zt).call(this,n),S(this,k,zt).call(this,r),S(T=p,k,xs).call(T,this),p;if(D&&Yr.size>0)for(let y of Yr)y.is_ready(this)&&(y.reveal(),y.queue_effects(r));S(this,k,bs).call(this,!0),S(this,k,ys).call(this,l(this,yo));var h=vi,x=fn;try{vi=!0;var d=Za(n);G&&Xa!==null&&Xa(),Za(r,d)}finally{vi=h,fn=x}l(this,Fn)?.resolve();var w=R;if(l(this,Ze).size===0&&(l(this,Je).length===0||w!==null)&&S(this,k,ho).call(this),D&&this.commit_writes(),w!==null&&ce!==null)for(let[y,b]of ce.reverted_values)w.previous.get(y)?.wv!==b.wv&&ce.reverted_values.delete(y);return w},gs=function(t){if(D){var r=new Set(t),n=new Set;for(let a of r){var o=a.reactions;if(o!==null)for(let f of o){var i=f.f;if((i&2)!==0){(i&1024)!==0&&ue(f,4096),r.add(f);continue}var s=f;n.has(s)||(n.add(s),(i&155648)===0&&!this.is_skipped(s)&&this.schedule(s,4096))}}}},tf=function(t,r,n,o){t.wv=o-1;for(var i=t.first;i!==null;){var s=i.f,a=(s&96)!==0,f=a&&i.wv<o,u=f||(s&139264)!==0||S(this,k,Ln).call(this,i);if(!u&&i.fn!==null){a?(s&64)!==0&&(i.wv=o-1):(s&4)!==0?r.push(i):D&&(s&16777224)!==0?n.push(i):Pr(i)&&or(i);var m=i.first;if(m!==null){i=m;continue}}for(;i!==null;){var c=i.next;if(c!==null){i=c;break}i=i.parent}}},rf=function(){for(var t=this.prev;t!==null;t=t.prev)if(!t.is_fork&&S(this,k,ws).call(this,t))return t;return null},ws=function(t){for(let r of this.current.keys())if(t.current.has(r))return!0;return!1},xs=function(t){var o;g&&fo(l(t,Je).length===0,"Batch has scheduled effects");for(let i of t.merge_requests)this.merge_requests.add(i);t.merge_requests.clear();for(let[i,s]of t.current){if(!this.previous.has(i)){let a=t.previous.get(i);a&&this.previous.set(i,a)}this.current.set(i,s)}for(let[i,s]of t.async_deriveds){let a=this.async_deriveds.get(i);a&&a!==s&&s.promise.then(a.resolve,a.reject),this.async_deriveds.set(i,s)}for(let[i,s]of t.records??[])if((i.f&16)===0){var r=this.records?.get(i);(this.records??(this.records=new Map)).set(i,s),t.records?.delete(i),$o(i,r)}if(t.async_deriveds.clear(),l(t,Ze).size>0){for(let[i,s]of l(t,Ze))l(this,Ze).set(i,(l(this,Ze).get(i)??0)+s);l(t,Ze).clear()}if(l(t,Gt).length>0){for(let i of l(t,Gt))l(this,Gt).push(i);l(t,Gt).length=0}if(l(t,jt).size>0){for(let[i,s]of l(t,jt))S(this,k,mi).call(this,i,s);l(t,jt).clear()}let n=()=>t.discard();this.oncommit(n),this.ondiscard(n),t.merged=this,S(o=t,k,ho).call(o)},mi=function(t,r){(r===2048||l(this,jt).get(t)!==2048)&&l(this,jt).set(t,r)},zt=function(t){for(var r=0;r<t.length;r+=1){var n=t[r],o=n.f&6144;o!==0&&(S(this,k,mi).call(this,n,n.dv===null?4096:o),ue(n,1024))}},nf=function(){var i;if(D){for(let s=Le;s!==null;s=s.next)if(s!==this){var t=s.id<this.id,r=[];for(let[a,f]of this.current){var n=s.current.get(a);if(n!==void 0)if(t&&f.v!==n.v&&!n.async)s.current.set(a,f);else continue;r.push(a)}if(!(!s.started||s.current.size===0)){var o=!0;for(let a of s.current.keys())if(!this.current.has(a)){o=!1;break}o&&t?s.discard():r.length>0&&(g&&fo(l(s,Je).length===0,"Batch has scheduled effects"),S(i=s,k,gs).call(i,r),di.add(s))}}this.current.clear(),this.previous.clear()}},ys=function(t){t===null||t.size===0||(ne(()=>{for(let[n,o]of t){if(o===null){n(this);continue}var r=xo();for(let[i,s]of o)r.reverted_values.has(i)&&r.reverted_values.set(i,s);try{n(this)}finally{ce=r.parent}}}),t.clear())},hi=function(t,r){(t.f&2048)===0&&ue(t,r),l(this,Je).push(t)},bs=function(t=!1){var r=this.records;if(r!==null){this.records=null;for(let[o,i]of r){if((o.f&16386)===0){var n=(o.f&4194304)!==0&&xi(i)&&!xi(o);if(t&&!n&&(ci(o,i),(o.f&4194304)!==0))for(let s=Le;s!==null;s=s.next)s!==this&&!s.records?.has(o)&&s.async_deriveds.get(o)?.reject(Ut);ff(o)}$o(o,i)}}},of=function(){if(D){var t=this.prev,r=Le;t.next=this.next,this.next===null?sn=t:this.next.prev=t,this.prev=null,this.next=r,r.prev=Le=this,this.id=r.id-1}},ho=function(){if(this.linked){var t=this.prev,r=this.next;t===null?Le=r:t.next=r,r===null?sn=t:r.prev=t,this.linked=!1,S(this,k,bs).call(this)}};var Qe=wi,Xa=null;function Vl(){for(var e=C??A;e!==null&&(e.f&64)!==0;)e=e.parent;return e!==null&&(e.f&4)===0||un!==null||ai!==null||R?.is_fork||ct}function Bn(e){return(g||D)&&Vl()&&(g&&xa(),D)?e?.():sf(e)}function sf(e){var t=nn,r=oe!==R?oe:null;nn=!0;try{var n;for(e&&(sf(),n=e());;){if(Pa(),R===null)return n;R.flush()}}finally{nn=t,oe=r}}function Hl(){if(g){var e=new Map;for(let r of R.current.keys())for(let[n,o]of r.updated??[]){var t=e.get(n);t||(t={error:o.error,count:0},e.set(n,t)),t.count+=o.count}for(let r of e.values())r.error&&console.error(r.error)}try{Aa()}catch(r){g&&he(r,"stack",{value:""}),it(r,ps)}}var vi=!1,fn=null,mr=null,wr=null;function ql(e){if((e.f&32772)!==4)return!1;for(var t=e.b;t!==null;t=t.parent)if(t.is_pending)return t.defer_effect(e),!0;return!1}function Za(e,t=null){var r=e.length;if(r===0)return t;for(var n=0;n<r;){var o=e[n++];if((o.f&24576)===0&&!R?.is_skipped(o)&&!ql(o)&&Pr(o)){mr=new Set;var i=Pn;if(or(o),o.edges===null&&o.first===null&&o.nodes===null&&o.teardown===null&&o.ac===null&&Ei(o),mr?.size>0){var s=ce;t!==null&&xo(t);var a=wr;wr=new Map(t);try{for(let u of mr){if((u.f&24576)!==0||R?.is_skipped(u))continue;let m=[u],c=u.parent;for(;c!==null;)mr.has(c)&&(mr.delete(c),m.push(c)),c=c.parent;for(let _=m.length-1;_>=0;_--){let p=m[_];(p.f&24576)!==0||R?.is_skipped(p)||or(p)}}}finally{wr=a,mr?.clear(),ce=s}}if(Pn!==i&&R!==null&&fn!==null)for(let u of fn){var f=R.current.get(u);f!==void 0&&f.wv>i&&(t??(t=new Map)).set(u,f)}}fn?.clear()}return mr=null,t}function Ul(e,t){for(var r=e.next;r!==null&&(r.is_fork||!r.current.has(t));)r=r.next;return r}function zl(e,t){To(),e.v=t.v,e.wv=t.wv,e.f=t.e?e.f|8388608:e.f&-8388609,(e.f&2)!==0&&(e.f|=67108864,Lr(e))}var Yn=!1;function af(e){var t=L,r=ut,n=oe;L=ut=oe=null;try{return e()}finally{L=t,ut=r,oe=n}}function Es(e,t){if(!(t!==0&&(e.f&32)!==0&&e.wv<t)){ue(e,1024);for(var r=e.first;r!==null;)Es(r,t),r=r.next}}var ko=null;function Ct(e,t){return e.label=t,$i(e.v,t),e}function $i(e,t){var r;try{r=e?.[Wo]}catch{return e}return r?.call(e,t),e}var vr=new Set;function us(e){vr=e}var bi=0;function lf(){bi++}function uf(){--bi===0&&vr.size>0&&Ss()}function ht(e,t){var r={f:0,v:e,reactions:null,equals:ei,rv:0,wv:0};return g&&Pt&&(r.created=t??Bt("created at"),r.updated=null,r.set_during_effect=!1,r.trace=null),r}function Hr(e,t){let r=ht(e,t);return li(r),r}function qr(e,t=!1,r=!0){var o;let n=ht(e);return t||(n.equals=ti),Ir&&r&&W!==null&&W.l!==null&&((o=W.l).s??(o.s=[])).push(n),n}function Ao(e){C!==null&&(!pt||(C.f&131072)!==0)&&Ht()&&(C.f&4325394)!==0&&(Ot===null||!Ot.has(e))&&Ma()}function yr(e,t,r=!1){return Ao(e),br(e,t,r)}function br(e,t,r=!1){let n=r?ir(t):t;return g&&$i(n,e.label),Ur(e,n,go)}function Ur(e,t,r=null){var n=e.equals(t)&&(e.f&8388608)===0,o=L?.get(e);if(!n||o!==void 0&&(o.e||!e.equals.call(o,t))){var i=Qe.ensure();if((e.f&67110914)===2050&&On(e),i.capture(e,t,n,!1,r),g){if(Pt||A!==null){e.updated??(e.updated=new Map),wo.add(e);let s=(e.updated.get("")?.count??0)+1;if(e.updated.set("",{error:null,count:s}),Pt||s>5){let a=Bt("updated at");if(a!==null){let f=e.updated.get(a.stack);f||(f={error:a,count:0},e.updated.set(a.stack,f)),f.count++}}}A!==null&&(e.set_during_effect=!0)}Ht()&&A!==null&&(A.f&1024)!==0&&(A.f&96)===0&&(Et===null?cf([e]):Et.push(e))}else ct&&Ts(e);return t}function Ss(){af(Wl)}function Wl(){for(let e of vr){(e.f&1024)!==0&&ue(e,4096);let t;try{t=Pr(e)}catch{t=!0}t&&or(e)}vr.clear()}function Ns(e){br(e,e.v+1)}var Kl=/^[a-zA-Z_$][a-zA-Z_$0-9]*$/;function Rs(e){return(L?.get(e)??e).v}function _f(e){var t=ct&&!Yn&&e.wv<=Hn?ce?.reverted_values.get(e):void 0;return(t??L?.get(e)??e).v}function ir(e){if(typeof e!="object"||e===null||je in e||jo in e)return e;let t=Qr(e);if(t!==Xi&&t!==va)return e;var r=new Map,n=cr(e),o=Hr(0),i=g&&Pt?Bt("created at"):null,s=zr,a=_=>{if(zr===s)return _();var p=C,h=zr;Se(null),Cs(s);var x=_();return Se(p),Cs(h),x};n&&(r.set("length",Hr(e.length,i)),g&&(e=Zl(e)));var f="";let u=!1;function m(_){if(!u){u=!0,f=_,Ct(o,"".concat(f," version"));for(let[p,h]of r)Ct(h,No(f,p));u=!1}}var c=(_,p)=>a(()=>{var h=p?.writable?p.value:re,x=Hr(h,i);try{x.v=ir(h)}catch{}return g&&Ct(x,No(f,_)),x});return new Proxy(e,{defineProperty(_,p,h){(!("value"in h)||h.configurable===!1||h.enumerable===!1||h.writable===!1)&&Oa(),Ao(o);var x=r.get(p);return x===void 0?a(()=>{var d=Hr(h.value,i);return r.set(p,d),g&&typeof p=="string"&&Ct(d,No(f,p)),d}):br(x,h.value,!0),!0},deleteProperty(_,p){Ao(o);var h=r.get(p);return h===void 0&&p in _&&(h=c(p,ze(_,p)),r.set(p,h)),h!==void 0&&(br(h,re),Ns(o)),!0},get(_,p,h){if(p===je)return e;if(g&&p===Wo)return m;var x=r.get(p),d=p in _;if(x===void 0&&(!d||ze(_,p)?.writable)&&(x=a(()=>{var E=ir(d?_[p]:re),T=Hr(E,i);return g&&Ct(T,No(f,p)),T}),r.set(p,x)),x!==void 0){var w=v(x);return w===re?void 0:w}return Reflect.get(_,p,h)},getOwnPropertyDescriptor(_,p){this.has?.(_,p);var h=Reflect.getOwnPropertyDescriptor(_,p),x=r.get(p);if(x!==void 0){var d=v(x);if(d===re)return;if(h&&"value"in h)h.value=d;else return{enumerable:!0,configurable:!0,value:d,writable:!0}}return h},has(_,p){if(p===je)return!0;var h=r.get(p),x=h===void 0&&Reflect.has(_,p);if(h!==void 0||(A!==null||C!==null)&&(!x||ze(_,p)?.writable)){h===void 0&&(h=a(()=>{var w=x?ir(_[p]):re,E=Hr(w,i);return g&&Ct(E,No(f,p)),E}),r.set(p,h));var d=v(h);return d!==re}return x},set(_,p,h,x){Ao(o);var d=r.get(p),w=p in _;if(n&&p==="length")for(var E=h;E<Rs(d);E+=1){var T=r.get(E+"");T===void 0&&E in _&&(T=c(E+"",ze(_,E)),r.set(E+"",T)),T!==void 0&&br(T,re)}var y=ze(_,p);if(d===void 0)(!w||y?.writable)&&(d=c(p,y),br(d,ir(h)),r.set(p,d));else{w=Rs(d)!==re;var b=a(()=>ir(h));br(d,b)}if(y?.set&&y.set.call(x,h),!w){if(n&&typeof p=="string"){var M=r.get("length"),se=Number(p);Number.isInteger(se)&&se>=Rs(M)&&br(M,se+1)}Ns(o)}return!0},ownKeys(_){v(o);var p=Reflect.ownKeys(_).filter(d=>{var w=r.get(d);return w===void 0||_f(w)!==re});for(var[h,x]of r)_f(x)!==re&&!(h in _)&&p.push(h);return p},setPrototypeOf(){Da()}})}function No(e,t){return typeof t=="symbol"?"".concat(e,"[Symbol(").concat(t.description??"",")]"):Kl.test(t)?"".concat(e,".").concat(t):/^\d+$/.test(t)?"".concat(e,"[").concat(t,"]"):"".concat(e,"['").concat(t,"']")}function Ti(e){try{if(e!==null&&typeof e=="object"&&je in e)return e[je]}catch{}return e}var Xl=new Set(["copyWithin","fill","pop","push","reverse","shift","sort","splice","unshift"]);function Zl(e){return new Proxy(e,{get(t,r,n){var o=Reflect.get(t,r,n);return Xl.has(r)?function(...i){lf();try{return o.apply(this,i)}finally{uf()}}:o}})}function df(){let e=Array.prototype,t=Array.__svelte_cleanup;t&&t();let{indexOf:r,lastIndexOf:n,includes:o}=e;e.indexOf=function(i,s){let a=r.call(this,i,s);if(a===-1){for(let f=s??0;f<this.length;f+=1)if(Ti(this[f])===i){Jo("array.indexOf(...)");break}}return a},e.lastIndexOf=function(i,s){let a=n.call(this,i,s??this.length-1);if(a===-1){for(let f=0;f<=(s??this.length-1);f+=1)if(Ti(this[f])===i){Jo("array.lastIndexOf(...)");break}}return a},e.includes=function(i,s){let a=o.call(this,i,s);if(!a){for(let f=0;f<this.length;f+=1)if(Ti(this[f])===i){Jo("array.includes(...)");break}}return a},Array.__svelte_cleanup=()=>{e.indexOf=r,e.lastIndexOf=n,e.includes=o}}var Os,pf,Ds,vf=os,mf=os;function hf(){if(Os===void 0){Os=window,pf=document;var e=Element.prototype,t=Node.prototype,r=Text.prototype;vf=ze(t,"firstChild").get,mf=ze(t,"nextSibling").get,Zi(e)&&(e[no]=void 0,e[Qi]=null,e[es]=void 0,e.__e=void 0),Zi(r)&&(r[oo]=void 0),g&&(Ds=/Firefox/.test(navigator.userAgent),he(e,"__svelte_meta",{value:null,enumerable:!1,writable:!0,configurable:!0}),df())}}function Ms(e){return $?$.createText(e):document.createTextNode(e)}function qn(){return $?$.createText(""):document.createTextNode("")}function et(){return $?$.createComment(""):document.createTextNode("")}function Fe(e){return $?$.getFirstChild(e):vf.call(e)}function Ee(e){return $?$.getNextSibling(e):mf.call(e)}function z(e,t){if(!N)return Fe(e);var r=Fe(O);if(r===null)r=ie(O,qn());else if(t&&ge(r)!==Or){var n=qn();return Ue(r,n),X(n),n}return t&&Do(r),X(r),r}function Er(e,t=!1){if(!N){var r=Fe(e);return Jl(r)&&ot(r)===""?Ee(r):r}if(t){if(ge(O)!==Or){var n=qn();return O&&Ue(O,n),X(n),n}Do(O)}return O}function Z(e,t=!1){if(!N)return Fe(e);var r=z(e,t);return V(e),r}function F(e,t=1,r=!1){let n=N?O:e;for(var o;t--;)o=n,n=Ee(n);if(!N)return n;if(r){if(ge(n)!==Or){var i=qn();return n===null?o&&Ql(o,i):Ue(n,i),X(i),i}Do(n)}return X(n),n}function Ro(e){if($){for(var t=$.getFirstChild(e);t!==null;){var r=$.getNextSibling(t);$.remove(t),t=r}return}e.textContent=""}function Co(){if(!D&&wr===null)return!1;var e=A.f;return(e&32768)!==0}function sr(e,t,r){return $?$.createElement(e):t==null||t===Xo?r?document.createElement(e,{is:r}):document.createElement(e):r?document.createElementNS(t,e,{is:r}):document.createElementNS(t,e)}function Dt(){return $?$.createFragment():document.createDocumentFragment()}function Oo(e=""){return $?$.createComment(e):document.createComment(e)}function cn(e,t,r=""){if($){$.setAttribute(e,t,r);return}if(t.startsWith("xlink:")){e.setAttributeNS("http://www.w3.org/1999/xlink",t,r);return}return e.setAttribute(t,r)}function Do(e){if($||e.nodeValue.length<65536)return;let t=e.nextSibling;for(;t!==null&&ge(t)===Or;)t.remove(),e.nodeValue+=t.nodeValue,t=e.nextSibling}function Jl(e){return $?!!e&&ge(e)===nt:e instanceof Comment}function ge(e){if(e!=null){if($){let t=$.getNodeType(e);return ma[t]}return e.nodeType}}function Si(e){return $?"":e.nodeName}function _n(e){return $?$.getLastChild(e):e.lastChild}function Un(e){return $?$.getParent(e):e.parentNode}function ie(e,t){return $?($.insert(e,t,null),t):e.appendChild(t)}function Ue(e,t){if($){var r=$.getParent(e);$.insert(r,t,e);return}e.before(t)}function Ql(e,t){if($){var r=$.getParent(e),n=$.getNextSibling(e);$.insert(r,t,n);return}e.after(t)}function dr(e){if($){$.remove(e);return}e.remove()}function Is(e,t){return $?($.remove(t),t):e.removeChild(t)}function gf(e,t){if($){$.setText(e,t);return}e.nodeValue=t}function ot(e){return $?$.getText(e):e.nodeValue}function Mo(e,t){return $?$.getAttribute(e,t):e.getAttribute(t)}function dn(e,t){if($){$.removeAttribute(e,t);return}e.removeAttribute(t)}function wf(e,t){return $&&Ta("importNode"),document.importNode(e,t)}function xf(e,t,r){e.classList.toggle(t,r)}var Ls=new WeakMap;function yf(e){var t=A;if(t===null)return e;if(g&&e instanceof Error&&!Ls.has(e)&&Ls.set(e,eu(e,t)),(t.f&32768)===0&&(t.f&4)===0)throw g&&!t.parent&&e instanceof Error&&bf(e),e;it(e,t)}function it(e,t){if(e===xt)throw e;if(!(t!==null&&(t.f&16384)!==0)){for(;t!==null;){if((t.f&128)!==0&&(t.f&33570816)===0){if((t.f&32768)===0)throw e;try{t.b.error(e);return}catch(r){e=r}}t=t.parent}throw g&&e instanceof Error&&bf(e),e}}function eu(e,t){let r=ze(e,"message");if(!(r&&!r.configurable)){for(var n=Ds?"  ":"	",o="\n".concat(n,"in ").concat(t.fn?.name||"<unknown>"),i=t.ctx;i!==null;)o+="\n".concat(n,"in ").concat(i.function?.[Rt].split("/").pop()),i=i.p;return{message:e.message+"\n".concat(o,"\n"),stack:e.stack?.split("\n").filter(s=>!s.includes("svelte/src/internal")).join("\n")}}}function bf(e){let t=Ls.get(e);t&&(he(e,"message",{value:t.message}),he(e,"stack",{value:t.stack}))}function tu(e,t){var r=t.last;r===null?t.last=t.first=e:(r.next=e,e.prev=r,t.last=e)}function ar(e,t){var r=A;if(g)for(;r!==null&&(r.f&131072)!==0;)r=r.parent;r!==null&&(r.f&8192)!==0&&(e|=8192);var n={ctx:W,deps:null,dv:null,edges:null,nodes:null,f:e|2048|512,first:null,fn:t,last:null,next:null,parent:r,b:r&&r.b,prev:null,teardown:null,wv:0,ac:null,r:$};g&&(n.component_function=Vt);var o=n;if((e&4)!==0)un!==null?un.push(n):Qe.ensure().schedule(n,2048);else if(t!==null){try{or(n)}catch(s){throw me(n),s}o.edges===null&&o.teardown===null&&o.nodes===null&&o.first===o.last&&(o.f&524288)===0&&(o=o.first,(e&16)!==0&&(e&65536)!==0&&o!==null&&(o.f|=65536))}if(o!==null&&(o.parent=r,r!==null&&tu(o,r),C!==null&&(C.f&2)!==0&&(e&64)===0)){var i=C;(i.effects??(i.effects=[])).push(o)}return n}function Vn(){return C!==null&&!pt}function Ie(e){let t=ar(8,null);return ue(t,1024),t.teardown=e,t}function Ya(e){return ar(4,e)}var $s=!1;function ki(e){Qe.ensure();let t=ar(524352,e);return()=>{me(t)}}function $f(e){Qe.ensure();let t=ar(524352,e);return(r={})=>new Promise(n=>{r.outro?$r(t,()=>{me(t),n(void 0)}):(me(t),n(void 0))})}function Mt(e){return ar(4,e)}function fs(e){return ar(4718592,e)}function tt(e,t=0){return ar(8|t,e)}function Pe(e,t=[],r=[],n=[]){si(n,t,r,o=>{ar(8,()=>{e(...o.map(v))})})}function at(e,t=0){var r=ar(16|t,e);return g&&(r.dev_stack=Yt),r}function pe(e){return ar(524320,e)}function Bs(e){var t=e.teardown;if(t!==null){e.teardown=null;let r=ct,n=Hn,o=ce,i=C;Fs(!0),Se(null);try{t.call(null)}catch(s){it(s,e.parent)}finally{Fs(r,n),yi(o),Se(i)}}}function po(e,t=!1){var r=e.first;for(e.first=e.last=null;r!==null;){vo(r);var n=r.next;(r.f&64)!==0?Sf(r):me(r,t),r=n}}function Tf(e){for(var t=e.first;t!==null;){var r=t.next;(t.f&64)!==0?(Ei(t),Sf(t)):(t.f&32)===0&&me(t),t=r}}function Sf(e){e.parent=e.prev=e.next=null,Ja(e)}function me(e,t=!0){var r=!1,n=G?Oe(e.r):null;try{(t||(e.f&262144)!==0)&&e.nodes!==null&&e.nodes.end!==null&&(kf(e.nodes.start,e.nodes.end),r=!0),e.f|=33554432,po(e,t&&!r),mo(e);var o=e.nodes&&e.nodes.t;if(o!==null)for(let s of o)s.stop();Bs(e)}finally{G&&De(n)}e.f^=33554432,e.f|=16384;var i=e.parent;i!==null&&i.first!==null&&Ei(e),g&&(e.component_function=null),e.next=e.prev=e.teardown=e.ctx=e.deps=e.dv=e.edges=e.fn=e.nodes=e.ac=e.b=e.r=null}function kf(e,t){for(;e!==null;){var r=e===t?null:Ee(e);dr(e),e=r}}function Ei(e){var t=e.parent,r=e.prev,n=e.next;r!==null&&(r.next=n),n!==null&&(n.prev=r),t!==null&&(t.first===e&&(t.first=n),t.last===e&&(t.last=r))}function $r(e,t,r=!0){var n=[];e.f|=256,Af(e,n,!0);var o=()=>{r&&me(e),t&&t()},i=n.length;if(i>0){var s=ce,a=()=>{if(!--i){var u=ce;try{s&&(s.derived_cache.clear(),yi(s)),o()}finally{s&&yi(u)}}};for(var f of n)f.out(a)}else o()}function Af(e,t,r){if((e.f&8192)===0){e.f^=8192;var n=e.nodes&&e.nodes.t;if(n!==null)for(let a of n)(a.is_global||r)&&t.push(a);for(var o=e.first;o!==null;){var i=o.next;if((o.f&64)===0){var s=(o.f&65536)!==0||(o.f&32)!==0&&(e.f&16)!==0;Af(o,t,s?r:!1)}o=i}}}function zn(e){e.f&=-257,Nf(e,!0)}function Nf(e,t){if((e.f&256)===0&&(e.f&8192)!==0){e.f^=8192;var r=D&&(e.f&128)!==0&&e.b?.is_pending;((e.f&1024)===0||r)&&Qe.ensure().schedule(e,4096);for(var n=e.first;n!==null;){var o=n.next,i=(n.f&65536)!==0||(n.f&32)!==0;Nf(n,i?t:!1),n=o}var s=e.nodes&&e.nodes.t;if(s!==null)for(let a of s)(a.is_global||t)&&a.in()}}function Gn(e,t){if(e.nodes){var r=G?Oe(e.r):null;try{for(var n=e.nodes.start,o=e.nodes.end;n!==null;){var i=n===o?null:Ee(n);ie(t,n),n=i}}finally{G&&De(r)}}}var Rf=null;function jn(e){var t=C,r=A;Se(null),Ne(null);try{return e()}finally{Se(t),Ne(r)}}var ct=!1,Hn=0;function Fs(e,t=Pn){ct=e,Hn=t}var Df={v:void 0,wv:0,e:!1,assigned:!1},C=null,pt=!1;function Se(e){C=e}var A=null;function Ne(e){A=e}var Ot=null;function li(e){C!==null&&(!D&&(C.f&2097152)!==0||(C.f&2)!==0)&&(Ot??(Ot=new Set)).add(e)}var ae=null,_t=0,vn=null,Et=null;function cf(e){Et=e}var Pn=1,pn=0,zr=pn;function Cs(e){zr=e}var fr=0,ft=null,In=0;function To(){fr!==0&&(ft?.clear(),In++)}function ou(){fr=0,ft=null}function Ga(e){if(ft!==null){var t=ft.get(e);if(t&&t.entry.wv===t.wv)return t.entry}}function ja(e,t,r){ft!==null&&r===In&&ft.set(e,{entry:t,wv:t.wv})}function So(e=!1){return e||To(),++Pn}function ks(e){return L===null?(Dn(e),e.wv):(e.f&2)!==0?Mn(e).wv:(L.get(e)??e).wv}function _o(e,t){if(e!==null){fr!==0&&L!==null&&(fr+=t.length,fr>1e5&&(ft??(ft=new Map)));for(var r=0;r<t.length;r++)if(ks(e[r])!==t[r])return!1}return!0}function ui(e,t,r=null){if(e!==null)for(var n=0;n<e.length;n++){var o=e[n];if((o.f&2)===0){if(ks(o)>t)return!0;continue}var i=o;if(L===null?Dn(o):i=Mn(o),i.wv>t){var s=i===o?(o.f&67108864)!==0:!("dv"in i);if(s)return!0;if(r===null)r=new Set;else if(r.has(i))continue;if(ui(i.deps,t,r))return!0;r.add(i)}}return!1}function As(e){return(e.f&4194320)!==0&&oe?.get_record(e)||e}function Pr(e){var t=e.f;if((t&6144)===0)return!1;if((t&67108864)!==0){if(ui(e.deps,e.wv))return!0}else{if((t&2048)!==0)return!0;var r=As(e),n=r.deps,o=r.dv;if(o===null)return!0;if(L===null){var i=fr!==0,s=In;if(i&&(fr+=o.length,fr>1e5&&(ft??(ft=new Map),(t&512)===0&&ft.get(e)===null)))return!1;for(var a=0,f=o.length;a<f;a++){var u=n[a];if(Dn(u),u.wv!==o[a])return!0}i&&(t&514)===2&&s===In&&ft?.set(e,null)}else if(!_o(n,o))return!0}return(t&512)!==0&&ue(e,1024),!1}function Mf(e,t,r){var n=e.reactions;if(n!==null&&!(!D&&Ot!==null&&Ot.has(e)))for(var o=r===void 0?2048:4096,i=0;i<n.length;i++){var s=n[i];if((s.f&2)!==0){var a=s;if(r??(r=new Set),r.has(a))continue;r.add(a),Mf(a,t,r)}else t===s&&Qe.ensure().schedule(t,o)}}var dt=null,Wt=!1;function Gr(e){Wt&&e&&jn(()=>e.abort($n))}function $o(e,t,r=!1){if(!(!Wt||!t?.ac)){for(var n=Le;n!==null;n=n.next)if(n.records?.get(e)===t&&!(r&&(n===oe||Ys(R,n))))return;Gr(t.ac),t.ac=null}}function iu(e,t){var r=R,n=(t&2)!==0;if(!(n&&ct&&!Yn)){var o=r===null||!r.is_fork;$o(e,oe?.records?.get(e),!0),(n?L===null||o&&xi(e):o)&&Gr(e.ac);for(var i=Le;i!==null;i=i.next)Ys(r,i)&&$o(e,i.records?.get(e),!0)}}function If(e){Gr(e.ac),e.ac=dt}function xi({deps:e,dv:t}){return t===null||t.some((r,n)=>e[n].wv!==r)}function Ys(e,t){return e!==null&&!e.is_fork&&!t.is_fork&&t.id<e.id&&(L===null||t.previous.size===0||e.folded.includes(t))}function vo(e){if(!Wt||(e.f&134217728)===0)return!1;e.f^=134217728,Gr(e.ac),e.ac=null;for(var t=Le;t!==null;t=t.next){var r=t.records?.get(e);r?.ac&&(Gr(r.ac),r.ac=null)}return!0}function su(e){return(e&4194304)===0&&(e&32784)!==32784?!1:oe!==null&&oe===R}function _s(e){let t=R;var r=ae,n=_t,o=vn,i=Et,s=C,a=Ot,f=W,u=pt,m=zr,c=e.f;ae=null,_t=0,vn=null,Et=null,C=(c&96)===0?e:null,Ot=null,pr(e.ctx),pt=!1,zr=++pn;var _=dt;dt=null,Wt&&(c&134217728)!==0&&iu(e,c);try{e.f|=2097152;var p=e.fn,h=p();if(e.f|=32768,Of(e,c,h,!1),Ht()&&Et!==null&&!pt&&(ae!==null||_t>0)&&(e.f&6146)===0)for(var x=0;x<Et.length;x++)Mf(Et[x],e);if(s!==null&&s!==e){if(pn++,s.deps!==null)for(let E=0;E<n;E+=1)s.deps[E].rv=pn;if(r!==null)for(let E of r)E.rv=pn;Et!==null&&(i===null?i=Et:i.push(...Et))}return h}catch(E){var d=E;try{d=yf(E)}finally{Of(e,c,d,d===E)}return d}finally{var w=dt?.signal;Wt&&t!==null&&w!==void 0&&w.addEventListener("abort",()=>{if(R!==null){let E=Ke(t);E!==R&&E.linked&&!E.is_fork&&R.merge_requests.add(E)}}),e.f^=2097152,ae=r,_t=n,vn=o,Et=i,C=s,Ot=a,pr(f),pt=u,zr=m,dt=_}}function Of(e,t,r,n){var o=e.deps,i=_t+(ae===null?0:ae.length),s=e.dv;if((e.f&16384)!==0){Gr(dt);return}if(Wt&&dt!==null&&(e.f&134217728)===0&&(Gr(dt),dt=null),(t&2)!==0&&ct&&!Yn){for(var a=0,f=0;f<i;f++){var u=f<_t?o[f]:ae[f-_t];a=Math.max(a,Hf(u))}Df={v:r,wv:a,e:n,assigned:(t&67108864)!==0};return}if((t&2)!==0&&L===null&&Le!==null&&Le.next!==null&&Ff(e,t),ae===null&&L===null&&s!==null&&i===o?.length&&e.edges===o&&(t&4194320)===0){for(var m=0;m<i;m++)s[m]=o[m].wv;s.length!==i&&(s.length=i),(t&2)!==0&&Lf(e,r,n),Wt&&(e.ac||dt)&&If(e);return}au(e,t,i,r,n)}function Lf(e,t,r){var n=e.f&-67108865;(r||(n&8388608)!==0||!e.equals(t))&&(e.v=t,e.wv=So(!0),n=r?n|8388608:n&-8388609),e.f=n,Lr(e)}function au(e,t,r,n,o){var i=su(t);if(L!==null&&(t&2)!==0){var s=L.get(e);s!==void 0&&s.wv!==e.wv&&(i=!0)}var a=e.deps,f=a;(ae!==null||_t!==a?.length)&&(f=_t===0?ae:a.slice(0,_t).concat(ae??[]));for(var u=!i&&L===null&&e.dv!==null?e.dv:[],m=0;m<r;m++){var c=f[m];u[m]=fu(c),L!==null&&(t&2)!==0&&(u[m]!==c.wv||(c.f&1026)===2)&&(i=!0)}u.length!==r&&(u.length=r),!i&&L!==null&&(t&2)!==0&&Ff(e,t);var _=i||Pf(e),p=Vn()&&(e.f&512)!==0,h=e.edges;if(i&&h!==null){if(ae!==null){e.edges=h=h.slice();for(c of ae)_r.call(h,c)||(h.push(c),p&&(c.reactions??(c.reactions=[])).push(e))}}else if(!_&&h===a){if(h!==null)for(m=_t;m<h.length;m++)Ai(e,h[m]);if(p&&ae!==null)for(c of ae)(c.reactions??(c.reactions=[])).push(e);e.edges=f}else{var x=new Set(f);if(_)for(var d=Le;d!==null;d=d.next)for(c of d.records?.get(e)?.deps??[])x.add(c);var w=_?Array.from(x):f;for(c of h??[])x.delete(c)||Ai(e,c);if(p)for(c of x)(c.reactions??(c.reactions=[])).push(e);e.edges=w}if(i){var E=oe;(E.records??(E.records=new Map)).set(e,(t&2)!==0?{deps:f,dv:u,v:n,e:o,wv:lu(e,E,n,o),ac:dt}:{deps:f,dv:u,ac:dt})}else e.deps=f,e.dv=u,Wt&&(e.ac||dt)&&If(e),(t&2)!==0&&(Lf(e,n,o),oe?.records?.delete(e))}function Ff(e,t){var r=e.dv;if(!(r===null||r.length===0||(t&67108864)!==0)){for(var n,o=Wt?e.ac:null,i=o!==null&&R!==null&&R.is_fork&&!o.signal.aborted,s=Le;s!==null;s=s.next)s!==oe&&!s.records?.has(e)&&(o===null||i||Ys(R,s))&&(n??(n={deps:e.deps,dv:r.slice(),v:e.v,wv:e.wv,e:(t&8388608)!==0}),(s.records??(s.records=new Map)).set(e,n));i&&n!==void 0&&(n.ac=o,e.ac=null)}}function fu(e){if(L===null)return e.wv;if((e.f&2)!==0){var t=ut,r=t.get(e);return r!==void 0?r.wv:vn?.get(e)??-1}return(L.get(e)??e).wv}function lu(e,t,r,n){if(!n){var o=t.get_record(e);if(o!==void 0&&!o.e&&e.equals.call(o,r))return o.wv;if((e.f&8388608)===0&&e.equals(r))return e.wv}return So(!0)}function ci(e,t){if(e.deps=t.deps,e.dv=(e.f&2)!==0?t.dv.slice():t.dv,(e.f&2)!==0){var r=e;r.v=t.v,r.wv=t.wv,r.f=(t.e?r.f|8388608:r.f&-8388609)&-67108865,Lr(r)}Wt&&Gr(e.ac),e.ac=t.ac??null,t.ac=null}function Pf(e){for(var t=Le;t!==null;t=t.next)if(t.records?.has(e))return!0;return!1}function ff(e){var t=e.edges,r=e.deps;if(!(t===r||Pf(e))){for(var n of t)(r===null||!_r.call(r,n))&&Ai(e,n);e.edges=r}}function Bf(e,t){var r=e.reactions??(e.reactions=[]);_r.call(r,t)||r.push(t)}function Ai(e,t){let r=t.reactions;if(r!==null){var n=pa.call(r,e);if(n!==-1){var o=r.length-1;o===0?r=t.reactions=null:(r[n]=r[o],r.pop())}}if(r===null&&(t.f&2)!==0&&(ae===null||!_r.call(ae,t))){var i=t;if((i.f&512)!==0&&(i.f^=512,ut?.delete(i)),i.v!==re&&Lr(i),Wt&&vo(i)){To(),ue(i,2048),i.dv=null;for(var s=Le;s!==null;s=s.next)s.records?.delete(i);ut?.delete(i)}za(i),mo(i)}}function mo(e){var t=e.edges;if(t!==null)for(var r=0;r<t.length;r++)Ai(e,t[r])}function or(e){var t=e.f;if((t&16384)===0){ue(e,1024);var r=A;A=e;var n=G?Oe(e.r):null;if(g){var o=Vt;ri(e.component_function);var i=Yt;Nn(e.dev_stack??Yt)}try{if((t&16777232)!==0?Tf(e):po(e),Bs(e),(e.f&16384)!==0)return;var s=_s(e);if(e.teardown=typeof s=="function"?s:null,(t&96)===0&&(e.wv=Pn),g&&Pt&&(e.f&2048)!==0&&e.edges!==null)for(var a of e.edges)a.set_during_effect&&(a.wv=So(),a.set_during_effect=!1)}finally{A=r,G&&De(n),g&&(ri(o),Nn(i))}}}function v(e){var t=e.f,r=(t&2)!==0,n=!1;Rf?.add(e);var o=null;if(C!==null&&!pt){var i=A!==null&&(A.f&16384)!==0;if(!i&&(Ot===null||!Ot.has(e))){n=r&&(e.f&512)===0&&(C.f&512)!==0;var s=C.deps;if((C.f&2097152)!==0)e.rv<pn&&(e.rv=pn,ae===null&&s!==null&&s[_t]===e?_t++:ae===null?ae=[e]:ae.push(e));else{o=C;var a=C.edges;(a===null||!_r.call(a,e))&&(C.edges=a===null?[e]:[...a,e]),Bf(e,C)}}}if(g){if(!pt&&oe===null&&mt&&!mt.warned&&(C===null||(C.f&2097152)===0)&&(mt.effect.f&2097152)===0&&!mt.effect_deps.has(e)){mt.warned=!0,ha(e.label);var f=Bt("traced at");f&&console.warn(f)}if(co.delete(e),Pt&&!pt&&ko!==null&&C!==null&&ko.reaction===C){if(e.trace)e.trace();else if(f=Bt("traced at"),f){var u=ko.entries.get(e);u===void 0&&(u={traces:[]},ko.entries.set(e,u));var m=u.traces[u.traces.length-1];f.stack!==m?.stack&&u.traces.push(f)}}}if(ct&&!Yn){var c=Vf(e);if(c!==void 0){if(c.e)throw c.v;return c.v}}var _;if(r){var p=e,h=(p.f&32768)===0;if(n&&(p.f|=512),(t&512)===0&&!h&&fr===0){fr=1;try{L===null?Dn(p):_=Mn(p)}finally{ou()}}else L===null?Dn(p):_=Mn(p);if(_!==void 0&&(p.f&512)===0&&C!==null&&!pt&&(C.f&2097152)!==0){var x=(vn??(vn=new Map)).get(p);vn.set(p,x===void 0||x===_.wv?_.wv:-1)}n&&!h&&(cs(p),Yf(p))}else L!==null&&(_=L.get(e));if(o!==null&&uu(o,e,_===void 0?e.wv:_.wv),_!==void 0&&_!==e){if(_.e)throw _.v;return _.v}if((e.f&8388608)!==0)throw e.v;return e.v}function uu(e,t,r){var n=As(e),o=n.deps;n.dv!==null&&(o===null||!_r.call(o,t))&&(n.deps=o===null?[t]:[...o,t],n.dv.push(r))}function Yf(e){if(e.f|=512,e.edges!==null)for(let t of e.edges)Bf(t,e),(t.f&2)!==0&&(t.f&512)===0&&(cs(t),Yf(t))}function Vf(e){var t=e.wv>Hn?void 0:ce?.reverted_values.get(e);if((e.f&2)===0)return t;var r=e,n=(ce??xo()).derived_cache,o=n.get(r);if(o!==void 0)return o;var i=t??L?.get(r),s=i===void 0?(r.f&67108864)!==0:i.assigned,a=i===void 0&&!s?r.dv:null,f=r.deps??[],u=s||a!==null,m=a?.length??f.length;i??(i={v:r.v,wv:r.wv,e:(r.f&8388608)!==0,assigned:(r.f&67108864)!==0});for(var c=0;u&&c<m;c++){var _=Hf(f[c]);u=a===null?_<=i.wv:_===a[c]}return u?o=i:(On(r),o=Df,i.wv<o.wv&&!i.e&&!o.e&&r.equals.call(i,o.v)&&(o.wv=i.wv)),n.set(r,o),o}function Hf(e){return(Vf(e)??L?.get(e)??e).wv}function ne(e){var t=pt;try{return pt=!0,e()}finally{pt=t}}function Ri(e){if(!(typeof e!="object"||!e||e instanceof EventTarget)){if(je in e)Ni(e);else if(!Array.isArray(e))for(let t in e){let r=e[t];typeof r=="object"&&r&&je in r&&Ni(r)}}}function Ni(e,t=new Set){if(typeof e=="object"&&e!==null&&!(e instanceof EventTarget)&&!t.has(e)){t.add(e),e instanceof Date&&e.getTime();for(let n in e)try{Ni(e[n],t)}catch{}let r=Qr(e);if(r!==Object.prototype&&r!==Array.prototype&&r!==Map.prototype&&r!==Set.prototype&&r!==Date.prototype){let n=Ki(r);for(let o in n){let i=n[o].get;if(i)try{i.call(e)}catch{}}}}}var _u=["allowfullscreen","async","autofocus","autoplay","checked","controls","default","disabled","formnovalidate","indeterminate","inert","ismap","loop","multiple","muted","nomodule","novalidate","open","playsinline","readonly","required","reversed","seamless","selected","webkitdirectory","defer","disablepictureinpicture","disableremoteplayback"];var qv=[..._u,"formNoValidate","isMap","noModule","playsInline","readOnly","value","volume","defaultValue","defaultChecked","srcObject","noValidate","allowFullscreen","disablePictureInPicture","disableRemotePlayback"];var du=["touchstart","touchmove"];function qf(e){return du.includes(e)}var pu=["$state","$state.raw","$derived","$derived.by"],Uv=[...pu,"$state.eager","$state.snapshot","$props","$props.id","$bindable","$effect","$effect.pre","$effect.tracking","$effect.root","$effect.pending","$inspect","$inspect().with","$inspect.trace","$host"];var Ci=Symbol("events"),Vs=Symbol("propagation stopped at"),mu=new Set,zf=new Set;var Oi=new Map;function Us(e){var t=new Set,r=n=>{for(var o=0;o<n.length;o++){var i=n[o];if(!t.has(i)){t.add(i);var s=qf(i);for(let u of[e,document]){var a=Oi.get(u);a===void 0&&(a=new Map,Oi.set(u,a));var f=a.get(i);f===void 0?(u.addEventListener(i,Gf,{passive:s}),a.set(i,1)):a.set(i,f+1)}}}};return r(En(mu)),zf.add(r),()=>{for(var n of t)for(let s of[e,document]){var o=Oi.get(s),i=o.get(n);--i==0?(s.removeEventListener(n,Gf),o.delete(n),o.size===0&&Oi.delete(s)):o.set(n,i)}zf.delete(r)}}var Hs=null,qs=!1;function Gf(e){var t=this,r=e.cancelBubble;if(!(r&&e[Vs]===t)){r||delete e[Vs];var n=t.ownerDocument,o=e.type,i=e.composedPath?.()||[],s=i[0]||e.target;Hs=e,qs||(qs=!0,setTimeout(()=>{qs=!1,Hs=null}));var a=0,f=Hs===e&&e[Ci];if(f){var u=i.indexOf(f);if(u!==-1&&(t===document||t===window)){e[Ci]=t;return}var m=i.indexOf(t);if(m===-1)return;u<=m&&(a=u)}if(s=i[a]||e.target,s!==t){he(e,"currentTarget",{configurable:!0,get(){return s||n}});var c=C,_=A;Se(null),Ne(null);try{for(var p,h=[];s!==null&&s!==t;){try{var x=s[Ci]?.[o];x!=null&&(!s.disabled||e.target===s)&&x.call(s,e)}catch(d){p?h.push(d):p=d}if(e.cancelBubble){r||(e[Vs]=t);break}a++,s=a<i.length?i[a]:null}if(p){for(let d of h)queueMicrotask(()=>{throw d});throw p}}finally{s=null,e[Ci]=t,delete e.currentTarget,Se(c),Ne(_)}}}}var wm=globalThis?.window?.trustedTypes&&globalThis.window.trustedTypes.createPolicy("svelte-trusted-html",{createHTML:e=>e});var Eu=rs?"template":"TEMPLATE";function wt(e,t){var r=A;r.nodes===null&&(r.nodes={start:e,end:t,a:null,t:null})}function jf(e,t){var r=Dt();for(var n of e){if(typeof n=="string"){ie(r,Ms(n));continue}if(n===void 0||n[0][0]==="/"){ie(r,Oo(n?n[0].slice(3):""));continue}let[a,f,...u]=n,m=a==="svg"?Tn:a==="math"?Zo:t;var o=sr(a,m,f?.is);for(var i in f)cn(o,i,f[i]);if(u.length>0){var s=Si(o)===Eu?o.content:o;ie(s,jf(u,Si(o)==="foreignObject"?void 0:m))}ie(r,o)}return r}function K(e,t){var r=(t&1)!==0;let n=(t&4)!==0?Tn:(t&8)!==0?Zo:void 0;var o;function i(){var s=jf(e,n);return r?s:Fe(s)}return()=>{if(N)return wt(O,null),O;var s;if($!==null?s=i():(o??(o=i()),s=wf(o,!0)),r){var a=Fe(s),f=_n(s);wt(a,f)}else wt(s,s);return s}}function Di(e=""){if(!N){var t=Ms(e+"");return wt(t,t),t}var r=O;return ge(r)!==Or?(Ue(r,r=qn()),X(r)):Do(r),wt(r,r),r}function mn(){if(N)return wt(O,null),O;var e=Dt(),t=Oo(""),r=et();return ie(e,t),ie(e,r),wt(t,r),e}function H(e,t){if(N){var r=A;((r.f&32768)===0||r.nodes.end===null)&&(r.nodes.end=O),We();return}e!==null&&Ue(e,t)}var Tu=589824,Wf=!1;var It,Io,Kt,hn,Re,$t,Tt,St,Wr,Wn,Kn,J,Kf,Xf,zs,jr,Zf,Gs,Mi,js,Ii=class{constructor(t,r,n,o){B(this,J);P(this,"parent");P(this,"is_pending",!1);P(this,"transform_error");B(this,It);B(this,Io,N?O:null);B(this,Kt);B(this,hn);B(this,Re);B(this,$t,null);B(this,Tt,null);B(this,St,null);B(this,Wr,null);P(this,"local_pending_count",0);B(this,Wn,!1);B(this,Kn,[]);P(this,"effect_pending",null);P(this,"effect_pending_subscriber",null);Y(this,It,t),Y(this,Kt,r),Y(this,hn,i=>{var s=A;s.b=this,s.f|=128,n(i)}),this.parent=A.b,this.transform_error=o??this.parent?.transform_error??(i=>i),Y(this,Re,at(()=>{if(N){let i=tn(l(this,Io));We();let s=D&&i==="[!";if(i.startsWith("[?")){let f=JSON.parse(i.slice("[?".length));S(this,J,Xf).call(this,f)}else s?S(this,J,Zf).call(this):S(this,J,Kf).call(this)}else S(this,J,Gs).call(this);if(D&&r.pending)return()=>{Yr.delete(this)}},Tu)),N&&Y(this,It,O)}defer_effect(t){l(this,Kn).push(t)}is_ready(t){return t.is_boundary_ready(l(this,$t))}reveal(){if(this.is_pending=!1,D&&Yr.delete(this),l(this,Tt)&&$r(l(this,Tt),()=>{Y(this,Tt,null)}),l(this,Wr)){var t=G?Oe(l(this,Re).r):null;try{Ue(l(this,It),l(this,Wr)),Y(this,Wr,null)}finally{G&&De(t)}}}queue_effects(t){for(let r of l(this,Kn))ue(r,2048),t.push(r);l(this,Kn).length=0}update_effect_pending(t){D&&(this.local_pending_count+=t,!(!this.effect_pending||l(this,Wn))&&(Y(this,Wn,!0),Ye(()=>{Y(this,Wn,!1),this.effect_pending&&Ur(this.effect_pending,this.local_pending_count)})))}error(t){if(t===xt||!Wf||!l(this,Kt).onerror&&!l(this,Kt).failed)throw t;D&&R?.is_fork?(l(this,$t)&&R.skip_effect(l(this,$t)),l(this,Tt)&&R.skip_effect(l(this,Tt)),l(this,St)&&R.skip_effect(l(this,St)),R.oncommit(()=>{S(this,J,jr).call(this)||S(this,J,js).call(this,t)})):S(this,J,js).call(this,t)}};It=new WeakMap,Io=new WeakMap,Kt=new WeakMap,hn=new WeakMap,Re=new WeakMap,$t=new WeakMap,Tt=new WeakMap,St=new WeakMap,Wr=new WeakMap,Wn=new WeakMap,Kn=new WeakMap,J=new WeakSet,Kf=function(){var t=N;try{Y(this,$t,pe(()=>l(this,hn).call(this,l(this,It))))}catch(r){t&&le(!0),this.error(r)}},Xf=function(t){let r=l(this,Kt).failed,{reset:n,invoke_onerror:o}=S(this,J,zs).call(this,t);Ye(o),r&&Y(this,St,pe(()=>{r(l(this,It),()=>t,()=>n)}))},zs=function(t){var r=!1,n=!1;let o=()=>{if(!S(this,J,jr).call(this)){if(r){ba();return}r=!0,n&&Ia(),l(this,St)!==null&&$r(l(this,St),()=>{Y(this,St,null)}),S(this,J,Mi).call(this,()=>{S(this,J,Gs).call(this)})}};return{reset:o,invoke_onerror:()=>{if(!S(this,J,jr).call(this))try{n=!0,l(this,Kt).onerror?.(t,o),n=!1}catch(s){it(s,l(this,Re)&&l(this,Re).parent)}}}},jr=function(){return(l(this,Re).f&33570816)!==0},Zf=function(){let t=l(this,Kt).pending;!D||!t||(this.is_pending=!0,Y(this,Tt,pe(()=>t(l(this,It)))),Ye(()=>{if(!S(this,J,jr).call(this)){var r=G?Oe(l(this,Re).r):null,n=Y(this,Wr,Dt()),o=et();ie(n,o);try{Y(this,$t,S(this,J,Mi).call(this,()=>pe(()=>l(this,hn).call(this,o))));var i=Qe.ensure();!D||this.is_ready(i)?this.reveal():Yr.add(this)}catch(s){try{this.error(s)}catch(a){it(a,l(this,Re).parent)}}finally{G&&De(r)}}}))},Gs=function(){try{this.local_pending_count=0,Y(this,$t,pe(()=>{l(this,hn).call(this,l(this,It))}));let n=D?l(this,Kt).pending:void 0;var t=Qe.ensure();if(n&&!this.is_ready(t)){this.is_pending=!0;var r=Y(this,Wr,Dt());Gn(l(this,$t),r),Y(this,Tt,pe(()=>n(l(this,It)))),Yr.add(this)}}catch(n){this.error(n)}},Mi=function(t){var r=A,n=C,o=W;Ne(l(this,Re)),Se(l(this,Re)),pr(l(this,Re).ctx);var i=G?Oe(l(this,Re).r):null;try{return Qe.ensure(),t()}finally{Ne(r),Se(n),pr(o),G&&De(i)}},js=function(t){if(!Wf)return;D&&this.is_pending&&(this.is_pending=!1,Yr.delete(this)),l(this,$t)&&(me(l(this,$t)),Y(this,$t,null)),l(this,Tt)&&(me(l(this,Tt)),Y(this,Tt,null)),l(this,St)&&(me(l(this,St)),Y(this,St,null)),N&&(X(l(this,Io)),An(),X(tr()));let r=l(this,Kt).failed,n=o=>{if(S(this,J,jr).call(this))return;let{reset:i,invoke_onerror:s}=S(this,J,zs).call(this,o);s(),r&&!S(this,J,jr).call(this)&&Y(this,St,S(this,J,Mi).call(this,()=>{try{return pe(()=>{var a=A;a.b=this,a.f|=128,r(l(this,It),()=>o,()=>i)})}catch(a){return it(a,l(this,Re).parent),null}}))};Ye(()=>{if(!S(this,J,jr).call(this)){var o;try{o=this.transform_error(t)}catch(i){it(i,l(this,Re)&&l(this,Re).parent);return}o!==null&&typeof o=="object"&&typeof o.then=="function"?o.then(n,i=>it(i,l(this,Re)&&l(this,Re).parent)):n(o)}})};var Ws=!0;function j(e,t){var n;var r=t==null?"":typeof t=="object"?"".concat(t):t;r!==(e[n=oo]??(e[n]=ot(e)))&&(e[oo]=r,gf(e,"".concat(r)))}function Tr(e,t){return Qf(e,t)}function Xs(e,t){t.intro=t.intro??!1;let r=t.target,n=N,o=O;try{for(var i=Fe(r);i&&(ge(i)!==nt||ot(i)!=="[");)i=Ee(i);if(!i)throw xt;le(!0),X(i);let s=Qf(e,{...t,anchor:i});return D&&R!==null&&R.commit_writes(),le(!1),s}catch(s){if(s instanceof Error&&s.message.split("\n").some(a=>a.startsWith("https://svelte.dev/e/")))throw s;return s!==xt&&console.warn("Failed to hydrate: ",s),t.recover===!1&&Na(),Ro(r),le(!1),Tr(e,t)}finally{le(n),X(o)}}function Qf(e,t){if(G&&t.renderer){var r=Oe(t.renderer);try{return Jf(e,t)}finally{De(r)}}return Jf(e,t)}function Jf(e,{target:t,anchor:r,props:n={},events:o,context:i,intro:s=!0,transformError:a,renderer:f}){var u=void 0,m=$f(()=>{var c=r??ie(t,et());new Ii(c,{pending:()=>{}},p=>{yt({});var h=W;if(i&&(h.c=i),o&&(n.$$events=o),N&&wt(p,null),Ws=s,u=e(p,n)||ni(),Ws=!0,N&&(A.nodes.end=O,O===null||ge(O)!==nt||ot(O)!=="]"))throw en(),xt;bt()},a);var _=f?null:Us(t);return()=>{if(_?.(),c!==r){var p=Un(c);p&&Is(p,c)}}});return Ks.set(u,m),u}var Ks=new WeakMap;function Zs(e,t){let r=Ks.get(e);return r?(Ks.delete(e),r(t)):(g&&ya(),Promise.resolve())}var lr,Xt,Zt,gn,Lo,Fo,Po,Bo,Sr=class{constructor(t,r=!0){P(this,"anchor");B(this,lr,new Map);B(this,Xt,new Map);B(this,Zt,new Map);B(this,gn,new Set);B(this,Lo,!0);B(this,Fo,null);B(this,Po,t=>{if(l(this,lr).has(t)){var r=G?Oe(l(this,Fo)):null;try{var n=l(this,lr).get(t),o=l(this,Xt).get(n);if(o)zn(o),l(this,gn).delete(n);else{var i=l(this,Zt).get(n);i&&(zn(i.effect),l(this,Xt).set(n,i.effect),l(this,Zt).delete(n),g&&(_n(i.fragment)[ts]=this.anchor),dr(_n(i.fragment)),Ue(this.anchor,i.fragment),o=i.effect,o.f&=-33554433)}l(this,Bo).call(this,t);for(let[s,a]of l(this,Xt)){if(s===n||l(this,gn).has(s))continue;let f=()=>{if(Array.from(l(this,lr).values()).includes(s)){var m=Dt();Gn(a,m),ie(m,et()),l(this,Zt).set(s,{effect:a,fragment:m})}else me(a);l(this,gn).delete(s),l(this,Xt).delete(s)};l(this,Lo)||!o?(l(this,gn).add(s),$r(a,f,!1)):f()}}finally{G&&De(r)}}});B(this,Bo,t=>{for(let n of l(this,lr).keys())(n===t||!n.linked)&&l(this,lr).delete(n);let r=Array.from(l(this,lr).values());for(let[n,o]of l(this,Zt))r.includes(n)||(me(o.effect),l(this,Zt).delete(n))});this.anchor=t,Y(this,Lo,r),Y(this,Fo,$)}ensure(t,r){var n=R,o=Co();if(r&&!l(this,Xt).has(t)&&!l(this,Zt).has(t))if(o){var i=Dt(),s=et();ie(i,s);var a=pe(()=>r(s));a.f|=33554432,n.unskip_new_effect(a),l(this,Zt).set(t,{effect:a,fragment:i})}else l(this,Xt).set(t,pe(()=>r(this.anchor)));if(l(this,lr).set(n,t),o){for(let[u,m]of l(this,Xt))u===t?n.unskip_effect(m):n.skip_effect(m);for(let[u,m]of l(this,Zt))u===t?n.unskip_effect(m.effect):n.skip_effect(m.effect);n.oncommit(l(this,Po)),n.ondiscard(l(this,Bo))}else if(N&&(this.anchor=O),l(this,Po).call(this,n),!D&&n!==null&&n.has_skipped_branches){var f=l(this,Xt).get(t);f!==void 0&&n.unskip_effect(f)}}};lr=new WeakMap,Xt=new WeakMap,Zt=new WeakMap,gn=new WeakMap,Lo=new WeakMap,Fo=new WeakMap,Po=new WeakMap,Bo=new WeakMap;function vt(e,t,r=!1){var n;N&&(n=O,We());var o=new Sr(e),i=r?65536:0;function s(a,f){if(N){var u=tn(n);if(a!==parseInt(u.substring(1))){var m=tr();X(m),o.anchor=m,le(!1),o.ensure(a,f),le(!0);return}}o.ensure(a,f)}at(()=>{var a=!1;t((f,u=0)=>{a=!0,s(u,f)}),a||s(-1,null)},i)}function el(e){var t,r,n="";if(typeof e=="string"||typeof e=="number")n+=e;else if(typeof e=="object")if(Array.isArray(e)){var o=e.length;for(t=0;t<o;t++)e[t]&&(r=el(e[t]))&&(n&&(n+=" "),n+=r)}else for(r in e)e[r]&&(n&&(n+=" "),n+=r);return n}function tl(){for(var e,t,r=0,n="",o=arguments.length;r<o;r++)(e=arguments[r])&&(t=el(e))&&(n&&(n+=" "),n+=t);return n}function Li(e){return typeof e=="object"?tl(e):e??""}var rl=[..." 	\n\r\f\xA0\v\uFEFF"];function nl(e,t,r){var n=e==null?"":""+e;if(t&&(n=n?n+" "+t:t),r){for(var o of Object.keys(r))if(r[o])n=n?n+" "+o:o;else if(n.length)for(var i=o.length,s=0;(s=n.indexOf(o,s))>=0;){var a=s+i;(s===0||rl.includes(n[s-1]))&&(a===n.length||rl.includes(n[a]))?n=(s===0?"":n.substring(0,s))+n.substring(a+1):s=a}}return n===""?null:n}function kr(e,t){return t}function Fu(e,t,r){for(var n=[],o=t.length,i,s=0;s<o;s++){let m=t[s];$r(m,()=>{if(i){if(i.pending.delete(m),i.done.add(m),i.pending.size===0){var c=e.outrogroups;Js(e,En(i.done)),c.delete(i),c.size===0&&(e.outrogroups=null)}}else n.push(m)},!1)}if(n.length===o){var a=r!==null&&e.pending.size===0;if(a){var f=r,u=Un(f);Ro(u),ie(u,f),e.items.clear()}Js(e,t,!a)}else{i={pending:new Set(t),done:new Set(n)};for(let m of n)i.pending.delete(m);(e.outrogroups??(e.outrogroups=new Set)).add(i)}}function fl(e){var t=new Set;for(let r of e.pending.values())for(let n of r)t.add(e.items.get(n).e);return t}function Js(e,t,r=!0){for(var n=e.pending.size>0?fl(e):void 0,o=0;o<t.length;o++){var i=t[o];if(n?.has(i)){i.f|=33554432;let s=Dt();Gn(i,s),i!==e.effect.last&&(Jt(e,i.prev,i.next),Jt(e,e.effect.last,i),Jt(e,i,null))}else me(t[o],r)}}function Pu(e,t){if(e.outrogroups!==null){for(let r of e.outrogroups)if(r.pending.has(t)||r.done.has(t))return!0}return!1}var ol=new WeakMap,il={};function sl(){var e=ol.get($??il);if(e)return e;var t=et();if($){var r=Dt();ie(r,t)}return ol.set($??il,t),t}function Qt(e,t,r,n,o,i=null){var s=e,a=new Map,f=(t&4)!==0,u=$;if(f){var m=e;s=N?X(Fe(m)):ie(m,et())}N&&We();var c=null,_=on(()=>{var y=r();return cr(y)?y:y==null?[]:En(y)});g&&Ct(_,"{#each ...}");var p=new Map,h=!0;function x(y){if((T.effect.f&16384)===0){var b=G?Oe(u):null;try{T.pending.delete(y);var M=v(_);T.fallback=c,Bu(T,M,s,t,n),c!==null&&(M.length===0?(c.f&33554432)===0?zn(c):(c.f^=33554432,Vo(c,null,s)):$r(c,()=>{c=null}))}finally{G&&De(b)}w()}}function d(y){T.pending.delete(y),(T.effect.f&16384)===0&&w()}function w(){for(var y,b=T.effect.last;b!==null;){var M=b.prev;if((b.f&32)!==0&&b!==c){if((b.f&33554432)===0)break;y??(y=fl(T)),!y.has(b)&&!Pu(T,b)&&me(b)}b=M}}var E=at(()=>{var y=v(_),b=y.length;let M=!1;if(N){var se=tn(s)==="[!";se!==(b===0)&&(s=tr(),X(s),le(!1),M=!0)}for(var ye=new Set,fe=R,Ce=Co(),ee=0;ee<b;ee+=1){N&&ge(O)===nt&&ot(O)==="]"&&(s=O,M=!0,le(!1));var q=y[ee],te=n(q,ee);if(g){var Ft=n(q,ee);te!==Ft&&ka(String(ee),String(te),String(Ft))}var be=h?null:a.get(te);be?(be.v&&Ur(be.v,q),be.i&&Ur(be.i,ee),Ce&&fe.unskip_effect(be.e)):(be=Yu(a,h?s:sl(),q,te,ee,o,t,r),h||(be.e.f|=33554432,Ce&&fe.unskip_new_effect(be.e)),a.set(te,be)),ye.add(te)}if(b===0&&i&&!c&&(h?c=pe(()=>i(s)):(c=pe(()=>i(sl())),c.f|=33554432,Ce&&fe.unskip_new_effect(c))),Ce&&c!==null&&(b===0?fe.unskip_effect(c):fe.skip_effect(c)),b>ye.size&&(g?Vu(y,n):ns("","","")),N&&b>0&&X(tr()),!h){if(p.set(fe,ye),Ce){for(let[er,Cr]of a)ye.has(er)||fe.skip_effect(Cr.e);fe.oncommit(x),fe.ondiscard(d)}else if(x(fe),!D&&fe!==null&&fe.has_skipped_branches){for(let er of ye){var At=a.get(er);At!==void 0&&fe.unskip_effect(At.e)}b===0&&c!==null&&fe.unskip_effect(c)}}M&&le(!0),v(_)}),T={effect:E,flags:t,items:a,pending:p,outrogroups:null,fallback:c};h=!1,N&&(s=O)}function Yo(e){for(;e!==null&&(e.f&32)===0;)e=e.next;return e}function Bu(e,t,r,n,o){var i=(n&8)!==0,s=t.length,a=e.items,f=Yo(e.effect.first),u,m=null,c,_=[],p=[],h,x,d,w;if(i)for(w=0;w<s;w+=1)h=t[w],x=o(h,w),d=a.get(x).e,(d.f&33554432)===0&&(d.nodes?.a?.measure(),(c??(c=new Set)).add(d));for(w=0;w<s;w+=1){if(h=t[w],x=o(h,w),d=a.get(x).e,e.outrogroups!==null)for(let ee of e.outrogroups)ee.pending.delete(d),ee.done.delete(d);if((d.f&8192)!==0&&(zn(d),i&&(d.nodes?.a?.unfix(),(c??(c=new Set)).delete(d))),(d.f&33554432)!==0)if(d.f^=33554432,d===f)Vo(d,null,r);else{var E=m?m.next:f;d===e.effect.last&&(e.effect.last=d.prev),d.prev&&(d.prev.next=d.next),d.next&&(d.next.prev=d.prev),Jt(e,m,d),Jt(e,d,E),Vo(d,E,r),m=d,_=[],p=[],f=Yo(m.next);continue}if(d!==f){if(u!==void 0&&u.has(d)){if(_.length<p.length){var T=p[0],y;m=T.prev;var b=_[0],M=_[_.length-1];for(y=0;y<_.length;y+=1)Vo(_[y],T,r);for(y=0;y<p.length;y+=1)u.delete(p[y]);Jt(e,b.prev,M.next),Jt(e,m,b),Jt(e,M,T),f=T,m=M,w-=1,_=[],p=[]}else u.delete(d),Vo(d,f,r),Jt(e,d.prev,d.next),Jt(e,d,m===null?e.effect.first:m.next),Jt(e,m,d),m=d;continue}for(_=[],p=[];f!==null&&f!==d;)(u??(u=new Set)).add(f),p.push(f),f=Yo(f.next);if(f===null)continue}(d.f&33554432)===0&&_.push(d),m=d,f=Yo(d.next)}if(e.outrogroups!==null){for(let ee of e.outrogroups)ee.pending.size===0&&(Js(e,En(ee.done)),e.outrogroups?.delete(ee));e.outrogroups.size===0&&(e.outrogroups=null)}if(f!==null||u!==void 0){var se=[];if(u!==void 0)for(d of u)(d.f&8192)===0&&se.push(d);for(;f!==null;)(f.f&8192)===0&&f!==e.fallback&&se.push(f),f=Yo(f.next);var ye=se.length;if(ye>0){var fe=(n&4)!==0&&s===0?r:null;if(i){for(w=0;w<ye;w+=1){var Ce=se[w].nodes?.a;Ce?.measure(),Ce?.capture_size()}for(w=0;w<ye;w+=1)se[w].nodes?.a?.set_position();for(w=0;w<ye;w+=1)se[w].nodes?.a?.set_transform()}Fu(e,se,fe)}}i&&Ye(()=>{if(c!==void 0)for(d of c)d.nodes?.a?.apply()})}function Yu(e,t,r,n,o,i,s,a){var f=(s&1)!==0?(s&16)===0?qr(r,!1,!1):ht(r):null,u=(s&2)!==0?ht(o):null;return g&&f&&(f.trace=()=>{a()[u?.v??o]}),{v:f,i:u,e:pe(()=>(i(t,f??r,u??o,a),()=>{e.delete(n)}))}}function Vo(e,t,r){if(e.nodes)for(var n=e.nodes.start,o=e.nodes.end,i=t&&(t.f&33554432)===0?t.nodes.start:r;n!==null;){var s=Ee(n);if(Ue(i,n),n===o)return;n=s}}function Jt(e,t,r){t===null?e.effect.first=r:t.next=r,r===null?e.effect.last=t:r.prev=t}function Vu(e,t){let r=new Map,n=e.length;for(let o=0;o<n;o++){let i=t(e[o],o);if(r.has(i)){let s=String(r.get(i)),a=String(o),f=String(i);f.startsWith("[object ")&&(f=null),ns(s,a,f)}r.set(i,o)}}function ea(e,t,r){Mt(()=>{var n=ne(()=>t(e,r?.())||{});if(r&&n?.update){var o=!1,i={};tt(()=>{var s=r();Ri(s),o&&ao(i,s)&&(i=s,n.update(s))}),o=!0}if(n?.destroy)return()=>n.destroy()})}function kt(e,t,r,n,o,i){var s=e[no];if(N||s!==r||s===void 0||G&&$!==null){var a=nl(r,n,i);(!N||a!==Mo(e,"class"))&&(a==null?dn(e,"class"):t?e.className=a:cn(e,"class",a)),e[no]=r}else if(i&&o!==i)for(var f in i){var u=!!i[f];(o==null||u!==!!o[f])&&xf(e,f,u)}return i}function Pi(e,t,r){if(e==null)return t(void 0),r&&r(void 0),Ge;let n=ne(()=>e.subscribe(t,r));return n.unsubscribe?()=>n.unsubscribe():n}var Xn=[];function Bi(e,t=Ge){let r=null,n=new Set;function o(a){if(ao(e,a)&&(e=a,r)){let f=!Xn.length;for(let u of n)u[1](),Xn.push(u,e);if(f){for(let u=0;u<Xn.length;u+=2)Xn[u][0](Xn[u+1]);Xn.length=0}}}function i(a){o(a(e))}function s(a,f=Ge){let u=[a,f];return n.add(u),n.size===1&&(r=t(o,i)||Ge),a(e),()=>{n.delete(u),n.size===0&&r&&(r(),r=null)}}return{set:o,update:i,subscribe:s}}function Yi(e){let t;return Pi(e,r=>t=r)(),t}var Vi=!1,ra=Symbol("unmounted");function Ar(e,t,r){let n=r[t]??(r[t]={store:null,source:qr(void 0),unsubscribe:Ge});if(g&&(n.source.label=t),n.store!==e&&!(ra in r))if(n.unsubscribe(),n.store=e??null,e==null)n.source.v=void 0,n.unsubscribe=Ge;else{var o=!0;n.unsubscribe=Pi(e,i=>{o?n.source.v=i:yr(n.source,i)}),o=!1}return e&&ra in r?Yi(e):v(n.source)}function Nr(){let e={};function t(){Ie(()=>{for(var r in e)e[r].unsubscribe();he(e,ra,{enumerable:!1,value:!0})})}return[e,t]}function na(e){var t=Vi;try{return Vi=!1,[e(),Vi]}finally{Vi=t}}function oa(e,t,r,n){var o=!Ir||(r&2)!==0,i=(r&8)!==0,s=(r&16)!==0,a=n,f=!0,u=void 0,m=()=>s&&o?(u??(u=Fr(n)),v(u)):(f&&(f=!1,a=s?ne(n):n),a);let c;if(i){var _=je in e||ro in e;c=ze(e,t)?.set??(_&&t in e?T=>e[t]=T:void 0)}var p,h=!1;i?[p,h]=na(()=>e[t]):p=e[t],p===void 0&&n!==void 0&&(p=m(),c&&(o&&Ra(t),c(p)));var x;if(o?x=()=>{var T=e[t];return T===void 0?m():(f=!0,T)}:x=()=>{var T=e[t];return T!==void 0&&(a=void 0),T===void 0?a:T},o&&(r&4)===0)return x;if(c){var d=e.$$legacy;return(function(T,y){return arguments.length>0?((!o||!y||d||h)&&c(y?x():T),T):x()})}var w=((r&1)!==0?Fr:on)(x);g&&(w.label=t),i&&v(w);var E=A;return(function(T,y){if(arguments.length>0){let b=y?v(w):o&&i?ir(T):T;return yr(w,b),a!==void 0&&(a=b),T}return(E.f&16384)!==0?w.v:v(w)})}function _l(e){return new ia(e)}var Rr,Lt,ia=class{constructor(t){B(this,Rr);B(this,Lt);var r=new Map,n=(s,a)=>{var f=qr(a,!1,!1);return r.set(s,f),f};let o=new Proxy({...t.props||{},$$events:{}},{get(s,a){return v(r.get(a)??n(a,Reflect.get(s,a)))},has(s,a){return a===ro?!0:(v(r.get(a)??n(a,Reflect.get(s,a))),Reflect.has(s,a))},set(s,a,f){return yr(r.get(a)??n(a,f),f),Reflect.set(s,a,f)}}),i={target:t.target,anchor:t.anchor,props:o,context:t.context,intro:t.intro??!1,recover:t.recover,transformError:t.transformError};Y(this,Lt,t.hydrate?Xs(t.component,i):Tr(t.component,i)),!D&&(!t?.props?.$$host||t.sync===!1)&&Bn(),Y(this,Rr,o.$$events);for(let s of Object.keys(l(this,Lt)))s==="$set"||s==="$destroy"||s==="$on"||he(this,s,{get(){return l(this,Lt)[s]},set(a){l(this,Lt)[s]=a},enumerable:!0});l(this,Lt).$set=s=>{Object.assign(o,s)},l(this,Lt).$destroy=()=>{Zs(l(this,Lt))}}$set(t){l(this,Lt).$set(t)}$on(t,r){l(this,Rr)[t]=l(this,Rr)[t]||[];let n=(...o)=>r.call(this,...o);return l(this,Rr)[t].push(n),()=>{l(this,Rr)[t]=l(this,Rr)[t].filter(o=>o!==n)}}$destroy(){l(this,Lt).$destroy()}};Rr=new WeakMap,Lt=new WeakMap;var wc;typeof HTMLElement=="function"&&(wc=class extends HTMLElement{constructor(t,r,n){super();P(this,"$$ctor");P(this,"$$s");P(this,"$$c");P(this,"$$cn",!1);P(this,"$$d",{});P(this,"$$r",!1);P(this,"$$p_d",{});P(this,"$$l",{});P(this,"$$l_u",new Map);P(this,"$$me");P(this,"$$shadowRoot",null);this.$$ctor=t,this.$$s=r,n&&(this.$$shadowRoot=this.attachShadow(n))}addEventListener(t,r,n){if(this.$$l[t]=this.$$l[t]||[],this.$$l[t].push(r),this.$$c){let o=this.$$c.$on(t,r);this.$$l_u.set(r,o)}super.addEventListener(t,r,n)}removeEventListener(t,r,n){if(super.removeEventListener(t,r,n),this.$$c){let o=this.$$l_u.get(r);o&&(o(),this.$$l_u.delete(r))}}async connectedCallback(){if(this.$$cn=!0,!this.$$c){let t=function(o){return i=>{let s=sr("slot");o!=="default"&&(s.name=o),H(i,s)}};if(await Promise.resolve(),!this.$$cn||this.$$c)return;let r={},n=xc(this);for(let o of this.$$s)o in n&&(o==="default"&&!this.$$d.children?(this.$$d.children=t(o),r.default=!0):r[o]=t(o));for(let o of this.attributes){let i=this.$$g_p(o.name);i in this.$$d||(this.$$d[i]=sa(i,o.value,this.$$p_d,"toProp"))}for(let o in this.$$p_d)!(o in this.$$d)&&this[o]!==void 0&&(this.$$d[o]=this[o],delete this[o]);this.$$c=_l({component:this.$$ctor,target:this.$$shadowRoot||this,props:{...this.$$d,$$slots:r,$$host:this}}),this.$$me=ki(()=>{tt(()=>{this.$$r=!0;for(let o of Wi(this.$$c)){if(!this.$$p_d[o]?.reflect)continue;this.$$d[o]=this.$$c[o];let i=sa(o,this.$$d[o],this.$$p_d,"toAttribute");i==null?this.removeAttribute(this.$$p_d[o].attribute||o):this.setAttribute(this.$$p_d[o].attribute||o,i)}this.$$r=!1})});for(let o in this.$$l)for(let i of this.$$l[o]){let s=this.$$c.$on(o,i);this.$$l_u.set(i,s)}this.$$l={}}}attributeChangedCallback(t,r,n){this.$$r||(t=this.$$g_p(t),this.$$d[t]=sa(t,n,this.$$p_d,"toProp"),this.$$c?.$set({[t]:this.$$d[t]}))}disconnectedCallback(){this.$$cn=!1,Promise.resolve().then(()=>{!this.$$cn&&this.$$c&&(this.$$c.$destroy(),this.$$me(),this.$$c=void 0)})}$$g_p(t){return Wi(this.$$p_d).find(r=>this.$$p_d[r].attribute===t||!this.$$p_d[r].attribute&&r.toLowerCase()===t)||t}});function sa(e,t,r,n){let o=r[e]?.type;if(t=o==="Boolean"&&typeof t!="boolean"?t!=null:t,!n||!r[e])return t;if(n==="toAttribute")switch(o){case"Object":case"Array":return t==null?null:JSON.stringify(t);case"Boolean":return t?"":null;case"Number":return t??null;default:return t}else switch(o){case"Object":case"Array":return t&&JSON.parse(t);case"Boolean":return t;case"Number":return t!=null?+t:t;default:return t}}function xc(e){let t={};return e.childNodes.forEach(r=>{t[r.slot||"default"]=!0}),t}if(g){let e=function(t){if(!(t in globalThis)){let r;Object.defineProperty(globalThis,t,{configurable:!0,get:()=>{if(r!==void 0)return r;Ca(t)},set:n=>{r=n}})}};e("$state"),e("$effect"),e("$derived"),e("$inspect"),e("$props"),e("$bindable")}hf();var dl;typeof window<"u"&&((dl=globalThis.__svelte??(globalThis.__svelte={})).v??(dl.v=new Set)).add("5");var _e=e=>typeof e=="number"&&Number.isFinite(e),rt=e=>_e(e)?new Date(e*1e3).toLocaleString("zh-CN",{hour12:!1,timeZoneName:"short"}):"\u672A\u77E5",wn=e=>_e(e)&&e>=0?(e*1e3).toFixed(1)+" ms":"",Hi=e=>e==="system"?"\u7CFB\u7EDF\u9ED8\u8BA4\u8DEF\u5F84":e==="proxy"?"\u663E\u5F0F\u4EE3\u7406\u8DEF\u5F84":e==="local"?"\u672C\u5730\u88AB\u52A8\u89C2\u6D4B":"\u672A\u77E5\u8DEF\u5F84";function Kr(e){if(!_e(e)||e<0)return"\u672A\u77E5";let t=Math.floor(e);return t<60?t+" \u79D2":t<3600?Math.floor(t/60)+" \u5206 "+t%60+" \u79D2":Math.floor(t/3600)+" \u5C0F\u65F6 "+Math.floor(t%3600/60)+" \u5206"}var Zn=e=>e==="success"?"ok":e==="failure"?"fail":"unknown";var bc=K([["circle",{cx:"7",cy:"7",r:"4.4"}],["path",{d:"M7 4.3V7.1L9.1 8.3"}]],5),Ec=K([["path",{d:"M3.2 7.3 5.7 9.8 10.8 4.2"}]],4),$c=K([["path",{d:"M4 4 10 10M10 4 4 10"}]],4),Tc=K([["path",{d:"M5.2 5.5a1.9 1.9 0 1 1 3.1 1.5c-.6.4-1.1.8-1.1 1.6"}],["circle",{cx:"7.2",cy:"10",r:".5"}]],5),Sc=K([["span",null,["svg",{class:"status-icon",viewBox:"0 0 14 14",width:"14",height:"14","aria-hidden":"true",fill:"none",stroke:"currentColor","stroke-width":"1.6","stroke-linecap":"round","stroke-linejoin":"round"},,]," "]]);function Jn(e,t){yt(t,!0);let r=oa(t,"stale",3,!1),n=new Map(Object.entries({success:"\u6210\u529F",failure:"\u5931\u8D25",observed:"\u5DF2\u89C2\u6D4B",unknown:"\u672A\u77E5",skipped:"\u5DF2\u8DF3\u8FC7"})),o=new Map(Object.entries({timeout:"\u8D85\u65F6",synthetic_timeout:"\u6A21\u62DF\u8D85\u65F6",dns_error:"DNS \u89E3\u6790\u9519\u8BEF",connect_error:"\u8FDE\u63A5\u9519\u8BEF",tls_error:"TLS \u9519\u8BEF",tls_verify_error:"TLS \u9A8C\u8BC1\u9519\u8BEF",tool_missing:"\u7F3A\u5C11\u5DE5\u5177"})),i=xe(()=>typeof t.error=="string"&&t.status==="failure"?o.get(t.error):void 0);var s=Sc(),a=z(s),f=z(a);{var u=h=>{var x=bc();An(),H(h,x)},m=h=>{var x=Ec();H(h,x)},c=h=>{var x=$c();H(h,x)},_=h=>{var x=Tc();An(),H(h,x)};vt(f,h=>{r()?h(u):t.status==="success"?h(m,1):t.status==="failure"?h(c,2):h(_,-1)})}V(a);var p=F(a);V(s),Pe((h,x)=>{kt(s,1,"badge ".concat(h??"")),j(p,"".concat(r()&&t.status?"\u5F53\u524D\u672A\u77E5 \xB7 \u5386\u53F2":"").concat(x??"").concat(v(i)?" \xB7 ".concat(v(i)):""))},[()=>r()?"unknown":Zn(t.status),()=>n.get(t.status??"")??"\u672A\u77E5"]),H(e,s),bt()}var kc=K([["path",{d:"M6 19a4 4 0 0 1-1-8 7 7 0 0 1 14 0 4 4 0 0 1-1 8ZM12 15V8m-3 3 3-3 3 3"}]],4),Ac=K([["path",{d:"M2 7a17 17 0 0 1 20 0L12 20Z",fill:"currentColor"}]],4),Nc=K([["li",null,["span",{class:"path-probe-id"}," "]," ",," ",["span",{class:"path-probe-ms"}," "]]]),Rc=K([["ul",{class:"path-probes"}]]),Cc=K([["p",{class:"muted"},"\u6682\u65E0\u63A2\u6D4B\u6570\u636E"]]),Oc=K([["article",null,["div",{class:"path-head"},["h2",null,["svg",{class:"tile","aria-hidden":"true",viewBox:"0 0 24 24"},,]," "],,]," ",," ",["details",null,["summary",null," "]," ",["p",null," "]]]]);function aa(e,t){yt(t,!0);let r=()=>Ar(t.view,"$view",n),[n,o]=Nr();var i=mn(),s=Er(i);Qt(s,16,()=>["system","proxy"],kr,(a,f)=>{let u=xe(()=>r().samples.filter(q=>q.path===f)),m=xe(()=>!r().fresh||!v(u).length||!v(u).every(r().recent)?void 0:v(u).some(q=>q.status==="failure")?"failure":v(u).every(q=>q.status==="success")?"success":void 0);var c=Oc(),_=z(c),p=z(_),h=z(p),x=z(h);{var d=q=>{var te=kc();H(q,te)},w=q=>{var te=Ac();H(q,te)};vt(x,q=>{f==="system"?q(d):q(w,-1)})}V(h);var E=F(h);V(p);var T=F(p);{let q=xe(()=>v(m)==="failure"&&v(u).length===1?v(u)[0].error:void 0),te=xe(()=>!r().fresh&&v(u).length>0);Jn(T,{get status(){return v(m)},get error(){return v(q)},get stale(){return v(te)}})}V(_);var y=F(_,2);{var b=q=>{var te=Rc();Qt(te,21,()=>v(u),Ft=>Ft.id,(Ft,be)=>{var At=Nc(),er=z(At),Cr=Z(er,!0),Xr=F(er,2);{var eo=ur=>{{let yn=xe(()=>!r().recent(v(be)));Jn(ur,{get status(){return v(be).status},get error(){return v(be).error},get stale(){return v(yn)}})}};vt(Xr,ur=>{(v(u).length>1||!v(m))&&ur(eo)})}var to=F(Xr,2),xn=Z(to,!0);V(At),Pe(ur=>{j(Cr,v(be).id||"\u672A\u77E5\u63A2\u6D4B"),j(xn,ur)},[()=>wn(v(be).timings?.total)||"\u672A\u63D0\u4F9B"]),H(Ft,At)}),V(te),H(q,te)},M=q=>{var te=Cc();H(q,te)};vt(y,q=>{v(u).length?q(b):q(M,-1)})}var se=F(y,2),ye=z(se),fe=Z(ye,!0),Ce=F(ye,2),ee=Z(Ce);V(se),V(c),Pe((q,te)=>{kt(c,1,"card status-".concat(q??"")),j(E," ".concat(te??"")),j(fe,f==="system"?"\u53EF\u80FD\u7ECF\u8FC7\u4EE3\u7406":"\u4EC5\u6307\u5B9A\u4EE3\u7406\u7AEF\u70B9"),j(ee,"".concat(f==="system"?"\u7CFB\u7EDF\u9ED8\u8BA4\u8DEF\u5F84\u53EF\u80FD\u7ECF\u8FC7 TUN\u3001\u51FA\u53E3\u8282\u70B9\u6216\u7CFB\u7EDF\u4EE3\u7406\uFF0C\u4E0D\u4EE3\u8868\u76F4\u8FDE\u3002":"\u6B64\u5904\u53EA\u89C2\u5BDF\u6307\u5B9A\u4EE3\u7406\u7AEF\u70B9\uFF0C\u4E0D\u4EE3\u8868\u5168\u90E8\u7CFB\u7EDF\u6D41\u91CF\u3002","\u6210\u529F\u4EC5\u9650\u672C\u7EC4\u6700\u8FD1\u63A2\u6D4B\uFF0C\u6837\u672C\u8FC7\u671F\u65F6\u5F53\u524D\u72B6\u6001\u672A\u77E5\u3002"))},[()=>Zn(v(m)),()=>Hi(f)]),H(a,c)}),H(e,i),bt(),o()}var Dc=K([["p",null," "]]),Mc=K([["details",null,["summary",null,,]," ",,]]),Ic=K([["p",{class:"muted"},"\u5FEB\u7167\u672A\u8BB0\u5F55\u7A7A\u7A97 \xB7 \u5386\u53F2\u8FDE\u7EED\u6027\u672A\u77E5"]]);function fa(e,t){yt(t,!0);let r=()=>Ar(t.view,"$view",n),[n,o]=Nr(),i=_=>_.reason==="collector_restart"?"\u91C7\u96C6\u5668\u91CD\u542F":_.reason==="sleep_or_clock_jump"?"\u4F11\u7720\u6216\u65F6\u949F\u8DF3\u53D8":_.reason||"\u672A\u77E5\u539F\u56E0",s=_=>_e(_.end)&&_e(_.start)?_.end-_.start:null,a=_=>_.reason==="collector_restart"&&(s(_)??0)>=180;var f=mn(),u=Er(f);{var m=_=>{let p=xe(()=>r().gaps[0]);var h=Mc(),x=z(h),d=z(x);{var w=y=>{var b=Di();Pe((M,se)=>j(b,"".concat(M??""," \xB7 ").concat(se??"")),[()=>i(v(p)),()=>Kr(s(v(p)))]),H(y,b)},E=y=>{var b=Di();Pe(M=>j(b,"".concat(r().gaps.length??""," \u6BB5\u7A7A\u7A97").concat(M??"")),[()=>r().gaps.some(a)?" \xB7 \u542B\u91CD\u542F\u7A7A\u7A97 \u2265 3 \u5206\u949F":""]),H(y,b)};vt(d,y=>{r().gaps.length===1?y(w):y(E,-1)})}V(x);var T=F(x,2);Qt(T,1,()=>r().gaps,kr,(y,b)=>{var M=Dc(),se=Z(M);Pe((ye,fe,Ce,ee,q)=>{kt(M,1,ye),j(se,"".concat(fe??""," \u2192 ").concat(Ce??""," \xB7 ").concat(ee??""," \xB7 ").concat(q??""))},[()=>Li(a(v(b))?"gap-long":"muted"),()=>rt(v(b).start),()=>rt(v(b).end),()=>i(v(b)),()=>Kr(s(v(b)))]),H(y,M)}),V(h),H(_,h)},c=_=>{var p=Ic();H(_,p)};vt(u,_=>{r().gaps.length?_(m):_(c,-1)})}H(e,f),bt(),o()}var Lc=K([["p",{class:"scale muted"}," "]]),Fc=K([["svg",{class:"duration","aria-hidden":"true",viewBox:"0 0 100 8",preserveAspectRatio:"none"},["rect",{height:"8"}]]],4),Pc=K([["div",null,["dt",null," "],["dd",null," "]]]),Bc=K([["dl",{class:"timings"}]]),Yc=K([["p",{class:"muted"}," "]]),Vc=K([["article",null,["div",{class:"row-head"},["h2",null," "],,]," ",["div",{class:"probe-reading"},["div",null,["strong",null," "]," ",["span",{class:"source-kind"}," "]," ",["div",{class:"muted"}," "]]," ",," ",["strong",{class:"duration-value"}," "]]," ",," ",," ",["details",{class:"evidence-fold"},["summary",null,"\u539F\u59CB\u8BC1\u636E"],["pre",{class:"evidence"}," "]]]]),Hc=K([["div",{class:"empty"},"\u6682\u65E0\u63A2\u6D4B\u7ED3\u679C \xB7 \u72B6\u6001\u672A\u77E5"]]),qc=K([,," ",,],1);function la(e,t){yt(t,!0);let r=()=>Ar(t.view,"$view",n),[n,o]=Nr(),i=[["dns","DNS"],["connect","\u8FDE\u63A5"],["tls","TLS"],["first_byte","\u9996\u5B57\u8282"]];function s(d){let w=d.timings?.total;return _e(w)&&w>=0?w:void 0}let a=xe(()=>r().samples.filter(r().recent).map(s).filter(_e)),f=xe(()=>v(a).length>1?Math.max(...v(a)):0);function u(d,w){let E=T=>d.setAttribute("width",String(T));return E(w),{update:E}}function m(d){let w=b=>b!=null&&b!==!1&&b!=="",E=w(d.interface_observation_error)?"\u63A5\u53E3\u89C2\u6D4B\u6709\u8BEF":Array.isArray(d.interfaces)?"\u63A5\u53E3 ".concat(d.interfaces.length," \u4E2A"):"\u63A5\u53E3\u672A\u77E5",T=w(d.route_observation_error)?"\u8DEF\u7531\u89C2\u6D4B\u6709\u8BEF":Array.isArray(d.ipv4_default_routes)?d.ipv4_default_routes.length?"\u6709 IPv4 \u9ED8\u8BA4\u8DEF\u7531":"\u65E0 IPv4 \u9ED8\u8BA4\u8DEF\u7531":"IPv4 \u9ED8\u8BA4\u8DEF\u7531\u672A\u77E5",y=w(d.service_observation_error)?"\u670D\u52A1\u89C2\u6D4B\u6709\u8BEF":d.services==null?"\u670D\u52A1\u89C2\u6D4B\u672A\u77E5":"\u670D\u52A1\u89C2\u6D4B\u65E0\u62A5\u9519";return[E,T,y].join(" \xB7 ")}function c(d){return JSON.stringify({error:d.error??null,http_status:d.http_status??null,timings_seconds:d.timings||{},...d.type==="passive"?{synthetic:d.synthetic??null,platform:d.platform,interfaces:d.interfaces,interface_states:d.interface_states,interface_observation_error:d.interface_observation_error,route_observation_error:d.route_observation_error,services:d.services,service_observation_error:d.service_observation_error,ipv4_default_routes:d.ipv4_default_routes,route_fingerprint:d.route_fingerprint,macos_readonly:d.macos_readonly??null}:{}},null,2)}var _=qc(),p=Er(_);{var h=d=>{var w=Lc(),E=Z(w);Pe(T=>j(E,"\u8FD1\u671F\u6837\u672C \xB7 \u540C\u4E00\u523B\u5EA6 0 \u2013 ".concat(T??"")),[()=>wn(v(f))]),H(d,w)};vt(p,d=>{v(f)>0&&d(h)})}var x=F(p,2);Qt(x,1,()=>r().samples,d=>d.id,(d,w)=>{let E=xe(()=>!r().recent(v(w))),T=xe(()=>s(v(w))),y=xe(()=>i.filter(([Be])=>wn(v(w).timings?.[Be])));var b=Vc(),M=z(b),se=z(M),ye=Z(se,!0),fe=F(se);Jn(fe,{get status(){return v(w).status},get error(){return v(w).error},get stale(){return v(E)}}),V(M);var Ce=F(M,2),ee=z(Ce),q=z(ee),te=Z(q,!0),Ft=F(q,2),be=Z(Ft,!0),At=F(Ft,2),er=Z(At,!0);V(ee);var Cr=F(ee,2);{var Xr=Be=>{var Nt=Fc(),Zr=z(Nt);ea(Zr,(Jr,bn)=>u?.(Jr,bn),()=>v(T)/v(f)*100),V(Nt),H(Be,Nt)};vt(Cr,Be=>{v(f)>0&&!v(E)&&v(T)!==void 0&&Be(Xr)})}var eo=F(Cr,2),to=Z(eo);V(Ce);var xn=F(Ce,2);{var ur=Be=>{var Nt=Bc();Qt(Nt,21,()=>v(y),kr,(Zr,Jr)=>{var bn=xe(()=>Ji(v(Jr),2));let yl=()=>v(bn)[0],bl=()=>v(bn)[1];var Gi=Pc(),_a=z(Gi),El=Z(_a,!0),$l=F(_a),Tl=Z($l,!0);V(Gi),Pe(Sl=>{j(El,bl()),j(Tl,Sl)},[()=>wn(v(w).timings?.[yl()])]),H(Zr,Gi)}),V(Nt),H(Be,Nt)};vt(xn,Be=>{v(y).length&&Be(ur)})}var yn=F(xn,2);{var qi=Be=>{var Nt=Yc(),Zr=Z(Nt,!0);Pe(Jr=>j(Zr,Jr),[()=>m(v(w))]),H(Be,Nt)};vt(yn,Be=>{v(w).type==="passive"&&Be(qi)})}var qo=F(yn,2),Ui=F(z(qo)),zi=Z(Ui,!0);V(qo),V(b),Pe((Be,Nt,Zr,Jr,bn)=>{kt(b,1,"card status-".concat(Be??"")),j(ye,v(w).id),j(te,Nt),j(be,v(w).type||"\u672A\u77E5"),j(er,Zr),j(to,"".concat(v(E)?"\u5386\u53F2":"","\u603B\u8017\u65F6 ").concat(Jr??"")),j(zi,bn)},[()=>v(E)?"unknown":Zn(v(w).status),()=>Hi(v(w).path),()=>rt(v(w).observed_at),()=>wn(v(T))||"\u672A\u63D0\u4F9B",()=>c(v(w))]),H(d,b)},d=>{var w=Hc();H(d,w)}),H(e,_),bt(),o()}var Uc=K([["article",null,["div",{class:"row-head"},["h2",null," "]," ",["span",null," "]]," ",["dl",{class:"details"},["div",null,["dt",null,"\u9996\u6B21\u5931\u8D25"],["dd",null," "]]," ",["div",null,["dt",null,"\u6062\u590D\u786E\u8BA4"],["dd",null," "]]," ",["div",null,["dt",null,"\u89C2\u6D4B\u533A\u95F4"],["dd",null," "]]]," ",["details",{class:"evidence-fold"},["summary",null,"\u4E8B\u4EF6\u8BC1\u636E \xB7 \u6839\u56E0\u672A\u5224\u5B9A"]," ",["dl",{class:"details"},["div",null,["dt",null,"\u4E0A\u6B21\u6210\u529F"],["dd",null," "]]," ",["div",null,["dt",null,"\u8FDE\u7EED\u5931\u8D25\u8FBE\u5230\u9608\u503C"],["dd",null," "]]," ",["div",null,["dt",null,"\u9996\u6B21\u89C2\u5BDF\u5230\u6062\u590D"],["dd",null," "]]]," ",["p",{class:"muted"}," "]]]]),zc=K([["div",{class:"empty"},"\u5F53\u524D\u5FEB\u7167\u672A\u8BB0\u5F55\u4E8B\u4EF6\uFF1B\u4E0D\u7B49\u540C\u4E8E\u7F51\u7EDC\u4ECE\u672A\u53D1\u751F\u6545\u969C\u3002"]]);function ua(e,t){yt(t,!0);let r=()=>Ar(t.view,"$view",n),[n,o]=Nr();var i=mn(),s=Er(i);Qt(s,1,()=>r().incidents,kr,(a,f)=>{let u=xe(()=>_e(v(f).recovered_at)&&v(f).end_reason==="recovered"),m=xe(()=>v(u)?"\u5DF2\u89C2\u5BDF\u5230\u6062\u590D":v(f).end_reason==="observation_gap"?"\u76D1\u63A7\u4E2D\u65AD \xB7 \u7ED3\u675F\u672A\u77E5":r().fresh?"\u672A\u8BB0\u5F55\u6062\u590D":"\u5F53\u524D\u672A\u77E5 \xB7 \u672A\u8BB0\u5F55\u6062\u590D");var c=Uc(),_=z(c),p=z(_),h=Z(p),x=F(p,2),d=Z(x,!0);V(_);var w=F(_,2),E=z(w),T=F(z(E)),y=Z(T,!0);V(E);var b=F(E,2),M=F(z(b)),se=Z(M,!0);V(b);var ye=F(b,2),fe=F(z(ye)),Ce=Z(fe,!0);V(ye),V(w);var ee=F(w,2),q=F(z(ee),2),te=z(q),Ft=F(z(te)),be=Z(Ft,!0);V(te);var At=F(te,2),er=F(z(At)),Cr=Z(er,!0);V(At);var Xr=F(At,2),eo=F(z(Xr)),to=Z(eo,!0);V(Xr),V(q);var xn=F(q,2),ur=Z(xn);V(ee),V(c),Pe((yn,qi,qo,Ui,zi,Be)=>{kt(c,1,"card ".concat(v(u)?"status-ok":"status-unknown")),j(h,"#".concat(v(f).id??"?"??""," \xB7 ").concat((v(f).probe||"\u672A\u77E5\u63A2\u6D4B")??"")),kt(x,1,"badge ".concat(v(u)?"ok":"unknown")),j(d,v(m)),j(y,yn),j(se,qi),j(Ce,qo),j(be,Ui),j(Cr,zi),j(to,Be),j(ur,"\u7ED3\u675F\u539F\u56E0\u4EE3\u7801 \xB7 ".concat(v(f).end_reason??"\u672A\u8BB0\u5F55"??""))},[()=>rt(v(f).first_failure),()=>v(u)?rt(v(f).recovered_at):"\u672A\u77E5",()=>_e(v(f).first_failure)&&v(u)?Kr(v(f).recovered_at-v(f).first_failure):"\u672A\u786E\u5B9A",()=>rt(v(f).last_success),()=>rt(v(f).confirmed_at),()=>rt(v(f).recovery_first)]),H(a,c)},a=>{var f=zc();H(a,f)}),H(e,i),bt(),o()}var Qn=e=>!!e&&typeof e=="object"&&!Array.isArray(e),ca=e=>Array.isArray(e)&&e.every(Qn);async function pl(e){if(!e.ok)return null;let t=await e.json();return!Qn(t)||t.schema_version!==1||["native_desktop","local_egress_control","channel_management","config_management","network_mutations","daemon"].some(r=>r in t&&typeof t[r]!="boolean")?null:t}async function vl(e){if(!e.ok)throw new Error("snapshot_http_error");let t=await e.json();if(!Qn(t)||t.schema_version!==1||!Qn(t.collector)||!ca(t.samples)||!ca(t.incidents)||!ca(t.gaps)||t.samples.some(r=>typeof r.id!="string"))throw new Error("invalid_snapshot");return{...t,schema_version:1,collector:t.collector,samples:t.samples,incidents:t.incidents,gaps:t.gaps}}async function ml(e,t,r,n){if(!n())throw new Error("read_only");let o=new AbortController,i=setTimeout(()=>o.abort(),r);try{let s=await fetch(e,{method:"POST",signal:o.signal,cache:"no-store",credentials:"same-origin",headers:{"Content-Type":"application/json",Accept:"application/json"},body:JSON.stringify(t)}),a=await s.json().catch(()=>null);if(!s.ok)throw new Error(Qn(a)&&typeof a.error=="string"?a.error:"http_"+s.status);if(!Qn(a))throw new Error("invalid_response");return a}finally{clearTimeout(i)}}var hl="nmd-theme";function gl(e){return e==="light"||e==="dark"?e:"system"}function wl(){let e=document.querySelectorAll("[data-theme-choice]");function t(r){let n=document.documentElement;r==="system"?delete n.dataset.theme:n.dataset.theme=r,e.forEach(o=>o.setAttribute("aria-pressed",String(o.dataset.themeChoice===r)))}try{t(gl(localStorage.getItem(hl)))}catch{t("system")}e.forEach(r=>r.addEventListener("click",()=>{let n=gl(r.dataset.themeChoice);t(n);try{localStorage.setItem(hl,n)}catch{}}))}function Gc(e){let t=new Date(e*1e3),r=t.toLocaleTimeString("zh-CN",{hour12:!1,hour:"2-digit",minute:"2-digit"});return"".concat(t.getMonth()+1,"/").concat(t.getDate()," ").concat(r)}function xl(e,t,r){let n=b=>document.getElementById(b),o=(b,M)=>{n(b).textContent=M},i=Date.now()/1e3,s=e?.collector,a=s?.data_origin==="demo",f=s?.last_sample_at,u=_e(f)?i-f:null,m=_e(s?.expected_cycle_seconds)?s.expected_cycle_seconds:_e(s?.interval_seconds)?s.interval_seconds:30,c=Math.max(30,m*2),_=!t&&s?.state==="fresh"&&u!==null&&u>=-2&&u<=c,p=b=>_&&_e(b.observed_at)&&i-b.observed_at>=-2&&i-b.observed_at<=c,h=!t&&s&&s.state!=="no_data"&&u!==null&&u>c;if(n("connection").hidden=_,n("snapshot-freshness").hidden=!_,o("snapshot-freshness",_?"".concat(Kr(Math.max(0,u)),"\u524D \xB7 \u6BCF 5 \u79D2\u5237\u65B0"):""),!_){let b=t?"".concat(t," \u5F53\u524D\u72B6\u6001\u672A\u77E5\uFF1B\u65E7\u8BB0\u5F55\u4EC5\u4F9B\u5386\u53F2\u53C2\u8003\u3002"):s&&s.state!=="no_data"?"\u8FC7\u671F\u6216\u65F6\u95F4\u65E0\u6548 \xB7 \u5F53\u524D\u7F51\u7EDC\u672A\u77E5 \xB7 \u91C7\u6837\u6709\u6548\u671F ".concat(c," \u79D2"):"\u5C1A\u65E0\u76D1\u63A7\u6570\u636E\u3002\u7F51\u7EDC\u72B6\u6001\u672A\u77E5\uFF0C\u8BF7\u901A\u8FC7 nmd CLI \u914D\u7F6E\u5E76\u542F\u52A8\u91C7\u96C6\u5668\u3002";o("connection",b)}o("collector-state",a?"\u6A21\u62DF\u6837\u672C":_?"\u6700\u8FD1\u6709\u91C7\u6837":"\u672A\u77E5"),r(a?"unknown":_?"success":h?"stale":"unknown"),o("collector-detail",a?"\u672A\u8FD0\u884C\u771F\u5B9E\u91C7\u96C6\u5668":_?"\u8FDB\u7A0B\u8FD0\u884C\u72B6\u6001\u672A\u9A8C\u8BC1":t?"\u65E0\u6CD5\u786E\u8BA4\u5F53\u524D\u76D1\u63A7\u72B6\u6001":s?.state==="no_data"?"\u5C1A\u65E0\u91C7\u96C6\u8BB0\u5F55":"\u6570\u636E\u4E0D\u65B0\u9C9C\u6216\u672A\u63D0\u4F9B"),n("sample-time").title=_e(f)?rt(f):"",o("sample-time",_e(f)?new Date(f*1e3).toLocaleTimeString("zh-CN",{hour12:!1,hour:"2-digit",minute:"2-digit",second:"2-digit"}):"\u2014"),o("sample-age",u===null?"\u6682\u65E0\u91C7\u6837\u65F6\u95F4":u<-2?"\u91C7\u6837\u65F6\u95F4\u5F02\u5E38":"".concat(Kr(Math.max(0,u)),"\u524D \xB7 \u672C\u5730\u65F6\u533A"));let x=(e?.incidents||[]).slice(0,100),d=x.filter(b=>!_e(b.recovered_at)&&!b.end_reason).length;o("incident-count",_?String(d):"\u672A\u77E5");let w=x.reduce((b,M)=>M.end_reason==="recovered"&&_e(M.recovered_at)?Math.max(b,M.recovered_at):b,-1/0),E=_&&!d&&_e(w),T="\u4EC5\u8BA1\u5FEB\u7167\u5185\u4E8B\u4EF6";o("incident-note",E?"\u6700\u8FD1\u6062\u590D ".concat(Gc(w)," \xB7 ").concat(T):T),n("incident-note").title=E?rt(w):"";let y=new Map;for(let b of e?.samples||[])y.has(b.id)||y.set(b.id,b);return{samples:Array.from(y.values()).slice(0,100),incidents:x,gaps:(e?.gaps||[]).slice(0,100),fresh:_,recent:p}}function jc(){let e=Bi({samples:[],incidents:[],gaps:[],fresh:!1,recent:()=>!1}),t={view:e};return Tr(aa,{target:document.getElementById("paths"),props:t}),Tr(fa,{target:document.getElementById("gaps"),props:t}),Tr(la,{target:document.getElementById("probe-list"),props:t}),Tr(ua,{target:document.getElementById("incident-list"),props:t}),e.set}return Dl(Wc);})();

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
