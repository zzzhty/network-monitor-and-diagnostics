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
"use strict";var NmdRead=(()=>{var Mo=Object.defineProperty;var cl=Object.getOwnPropertyDescriptor;var _l=Object.getOwnPropertyNames;var dl=Object.prototype.hasOwnProperty;var Js=e=>{throw TypeError(e)};var pl=(e,t,r)=>t in e?Mo(e,t,{enumerable:!0,configurable:!0,writable:!0,value:r}):e[t]=r;var vl=(e,t)=>{for(var r in t)Mo(e,r,{get:t[r],enumerable:!0})},ml=(e,t,r,n)=>{if(t&&typeof t=="object"||typeof t=="function")for(let o of _l(t))!dl.call(e,o)&&o!==r&&Mo(e,o,{get:()=>t[o],enumerable:!(n=cl(t,o))||n.enumerable});return e};var hl=e=>ml(Mo({},"__esModule",{value:!0}),e);var L=(e,t,r)=>pl(e,typeof t!="symbol"?t+"":t,r),Mi=(e,t,r)=>t.has(e)||Js("Cannot "+r);var l=(e,t,r)=>(Mi(e,t,"read from private field"),r?r.call(e):t.get(e)),F=(e,t,r)=>t.has(e)?Js("Cannot add the same private member more than once"):t instanceof WeakSet?t.add(e):t.set(e,r),P=(e,t,r,n)=>(Mi(e,t,"write to private field"),n?n.call(e,r):t.set(e,r),r),T=(e,t,r)=>(Mi(e,t,"access private method"),r);var Tc={};vl(Tc,{capabilities:()=>el,date:()=>Xe,finite:()=>pe,installTheme:()=>il,mountViews:()=>$c,overview:()=>sl,postJSON:()=>rl,snapshot:()=>tl});var v=!1;var or=Array.isArray,Qs=Array.prototype.indexOf,ir=Array.prototype.includes,pn=Array.from,Ii=Object.keys,ve=Object.defineProperty,Be=Object.getOwnPropertyDescriptor;var Li=Object.prototype,ea=Array.prototype,vn=Object.getPrototypeOf,Fi=Object.isExtensible;var He=()=>{};function Io(e){for(var t=0;t<e.length;t++)e[t]()}function Lo(){var e,t,r=new Promise((n,o)=>{e=n,t=o});return{promise:r,resolve:e,reject:t}}function Pi(e,t){if(Array.isArray(e))return e;if(t===void 0)return Array.from(e);if(!(Symbol.iterator in Object(e))){let n=Math.min(t,e.length);return Array.from({length:n},(o,i)=>e[i])}let r=[];for(let n of e)if(r.push(n),r.length===t)break;return r}var _t=Symbol("$state"),Fo=Symbol("component"),Gn=Symbol("legacy props"),Po=Symbol("proxy path"),Yi=Symbol("attributes"),jn=Symbol("class"),Bi=Symbol("style"),Wn=Symbol("text");var Hi=Symbol("hmr anchor"),mn=new class extends Error{constructor(){super(...arguments);L(this,"name","StaleReactionError");L(this,"message","The reaction that called `getAbortSignal()` was re-run or destroyed")}},Vi=!!globalThis.document?.contentType&&globalThis.document.contentType.includes("xml"),Kn=1,Ar=3,Ze=8,Yo=11,ta={fragment:Yo,element:Kn,text:Ar,comment:Ze};var gt={};var J=Symbol("uninitialized"),Tt=Symbol("filename");var Bo="http://www.w3.org/1999/xhtml",hn="http://www.w3.org/2000/svg",Ho="http://www.w3.org/1998/Math/MathML";var Nr="font-weight: bold",Rr="font-weight: normal";function ra(e){v?console.warn("%c[svelte] await_reactivity_loss\n%cDetected reactivity loss when reading `".concat(e,"`. This happens when state is read in an async function after an earlier `await`\nhttps://svelte.dev/e/await_reactivity_loss"),Nr,Rr):console.warn("https://svelte.dev/e/await_reactivity_loss")}function na(e,t){v?console.warn("%c[svelte] await_waterfall\n%cAn async derived, `".concat(e,"` (").concat(t,") was not read immediately after it resolved. This often indicates an unnecessary waterfall, which can slow down your app\nhttps://svelte.dev/e/await_waterfall"),Nr,Rr):console.warn("https://svelte.dev/e/await_waterfall")}function oa(){v?console.warn("%c[svelte] derived_inert\n%cReading a derived belonging to a now-destroyed effect may result in stale values\nhttps://svelte.dev/e/derived_inert",Nr,Rr):console.warn("https://svelte.dev/e/derived_inert")}function ia(){v?console.warn("%c[svelte] flush_sync_ignored\n%cIn Svelte 6, `flushSync` will be a no-op while updates are being processed. Its callback will still run, but pending updates will not be flushed by this call. Using the `experimental.async` flag opts into this behaviour today\nhttps://svelte.dev/e/flush_sync_ignored",Nr,Rr):console.warn("https://svelte.dev/e/flush_sync_ignored")}function jr(e){v?console.warn("%c[svelte] hydration_mismatch\n%c".concat(e?"Hydration failed because the initial UI does not match what was rendered on the server. The error occurred near ".concat(e):"Hydration failed because the initial UI does not match what was rendered on the server","\nhttps://svelte.dev/e/hydration_mismatch"),Nr,Rr):console.warn("https://svelte.dev/e/hydration_mismatch")}function sa(){v?console.warn("%c[svelte] lifecycle_double_unmount\n%cTried to unmount a component that was not mounted\nhttps://svelte.dev/e/lifecycle_double_unmount",Nr,Rr):console.warn("https://svelte.dev/e/lifecycle_double_unmount")}function Vo(e){v?console.warn("%c[svelte] state_proxy_equality_mismatch\n%cReactive `$state(...)` proxies and the values they proxy have different identities. Because of this, comparisons with `".concat(e,"` will produce unexpected results\nhttps://svelte.dev/e/state_proxy_equality_mismatch"),Nr,Rr):console.warn("https://svelte.dev/e/state_proxy_equality_mismatch")}function aa(){v?console.warn("%c[svelte] svelte_boundary_reset_noop\n%cA `<svelte:boundary>` `reset` function only resets the boundary the first time it is called\nhttps://svelte.dev/e/svelte_boundary_reset_noop",Nr,Rr):console.warn("https://svelte.dev/e/svelte_boundary_reset_noop")}var N=!1;function oe(e){N=e}var O;function W(e){if(e===null)throw jr(),gt;return O=e}function Ve(){return W(ge(O))}function j(e){if(N){if(ge(O)!==null)throw jr(),gt;O=e}}function xn(e=1){if(N){for(var t=e,r=O;t--;)r=ge(r);O=r}}function jt(e=!0){for(var t=0,r=O;;){if(me(r)===Ze){var n=Je(r)??"";if(n==="]"){if(t===0)return r;t-=1}else(n==="["||n==="[!"||n.startsWith("[?")||n[0]==="["&&!isNaN(Number(n.slice(1))))&&(t+=1)}var o=ge(r);e&&sr(r),r=o}}function Wr(e){if(!e||me(e)!==Ze)throw jr(),gt;return Je(e)??""}function Uo(e){return e===this.v}function zo(e,t){return e!=e?t==t:e!==t||e!==null&&typeof e=="object"||typeof e=="function"}function Go(e){return!zo(e,this.v)}function fa(e){if(v){let t=new Error("invariant_violation\nAn invariant violation occurred, meaning Svelte's internal assumptions were flawed. This is a bug in Svelte, not your app \u2014 please open an issue at https://github.com/sveltejs/svelte, citing the following message: \"".concat(e,'"\nhttps://svelte.dev/e/invariant_violation'));throw t.name="Svelte error",t}else throw new Error("https://svelte.dev/e/invariant_violation")}function ua(e){if(v){let t=new Error("custom_renderer_unsupported_operation\n`".concat(e,"` is not supported when rendering with a custom renderer\nhttps://svelte.dev/e/custom_renderer_unsupported_operation"));throw t.name="Svelte error",t}else throw new Error("https://svelte.dev/e/custom_renderer_unsupported_operation")}function ca(){if(v){let e=new Error("derived_references_self\nA derived value cannot reference itself recursively\nhttps://svelte.dev/e/derived_references_self");throw e.name="Svelte error",e}else throw new Error("https://svelte.dev/e/derived_references_self")}function qi(e,t,r){if(v){let n=new Error("each_key_duplicate\n".concat(r?"Keyed each block has duplicate key `".concat(r,"` at indexes ").concat(e," and ").concat(t):"Keyed each block has duplicate key at indexes ".concat(e," and ").concat(t),"\nhttps://svelte.dev/e/each_key_duplicate"));throw n.name="Svelte error",n}else throw new Error("https://svelte.dev/e/each_key_duplicate")}function _a(e,t,r){if(v){let n=new Error("each_key_volatile\nKeyed each block has key that is not idempotent \u2014 the key for item at index ".concat(e," was `").concat(t,"` but is now `").concat(r,"`. Keys must be the same each time for a given item\nhttps://svelte.dev/e/each_key_volatile"));throw n.name="Svelte error",n}else throw new Error("https://svelte.dev/e/each_key_volatile")}function da(){if(v){let e=new Error("effect_update_depth_exceeded\nMaximum update depth exceeded. This typically indicates that an effect reads and writes the same piece of state\nhttps://svelte.dev/e/effect_update_depth_exceeded");throw e.name="Svelte error",e}else throw new Error("https://svelte.dev/e/effect_update_depth_exceeded")}function pa(){if(v){let e=new Error("hydration_failed\nFailed to hydrate the application\nhttps://svelte.dev/e/hydration_failed");throw e.name="Svelte error",e}else throw new Error("https://svelte.dev/e/hydration_failed")}function Ui(){if(v){let e=new Error("invalid_bundler_config\nSvelte's DOM operations have not been initialized. This can happen if a bundler incorrectly removes side-effect-only imports. Check the `sideEffects` setting in your package.json\nhttps://svelte.dev/e/invalid_bundler_config");throw e.name="Svelte error",e}else throw new Error("https://svelte.dev/e/invalid_bundler_config")}function va(e){if(v){let t=new Error("props_invalid_value\nCannot do `bind:".concat(e,"={undefined}` when `").concat(e,"` has a fallback value\nhttps://svelte.dev/e/props_invalid_value"));throw t.name="Svelte error",t}else throw new Error("https://svelte.dev/e/props_invalid_value")}function ma(e){if(v){let t=new Error("rune_outside_svelte\nThe `".concat(e,"` rune is only available inside `.svelte` and `.svelte.js/ts` files\nhttps://svelte.dev/e/rune_outside_svelte"));throw t.name="Svelte error",t}else throw new Error("https://svelte.dev/e/rune_outside_svelte")}function ha(){if(v){let e=new Error("state_descriptors_fixed\nProperty descriptors defined on `$state` objects must contain `value` and always be `enumerable`, `configurable` and `writable`.\nhttps://svelte.dev/e/state_descriptors_fixed");throw e.name="Svelte error",e}else throw new Error("https://svelte.dev/e/state_descriptors_fixed")}function ga(){if(v){let e=new Error("state_prototype_fixed\nCannot set prototype of `$state` object\nhttps://svelte.dev/e/state_prototype_fixed");throw e.name="Svelte error",e}else throw new Error("https://svelte.dev/e/state_prototype_fixed")}function wa(){if(v){let e=new Error("state_unsafe_mutation\nUpdating state inside `$derived(...)`, `$inspect(...)` or a template expression is forbidden. If the value should not be reactive, declare it without `$state`\nhttps://svelte.dev/e/state_unsafe_mutation");throw e.name="Svelte error",e}else throw new Error("https://svelte.dev/e/state_unsafe_mutation")}function xa(){if(v){let e=new Error("svelte_boundary_reset_onerror\nA `<svelte:boundary>` `reset` function cannot be called while an error is still being handled\nhttps://svelte.dev/e/svelte_boundary_reset_onerror");throw e.name="Svelte error",e}else throw new Error("https://svelte.dev/e/svelte_boundary_reset_onerror")}var D=!1,Cr=!1,Ot=!1,V=!1;var Kr=[];function ba(){var e=Kr;Kr=[],Io(e)}function Me(e){if(Kr.length===0&&!Xr){var t=Kr;queueMicrotask(()=>{t===Kr&&ba()})}Kr.push(e)}function Ea(){for(;Kr.length>0;)ba()}var wl=-7169;function ie(e,t){e.f=e.f&wl|t}function Or(e){(e.f&512)!==0||e.edges===null?ie(e,1024):ie(e,4096)}function Dt(e){let t=new Error,r=xl();return r.length===0?null:(r.unshift("\n"),ve(t,"stack",{value:r.join("\n")}),ve(t,"name",{value:e}),t)}function xl(){let e=Error.stackTraceLimit;Error.stackTraceLimit=1/0;let t=new Error().stack;if(Error.stackTraceLimit=e,!t)return[];let r=t.split("\n"),n=[];for(let o=0;o<r.length;o++){let i=r[o],s=i.replaceAll("\\","/");if(i.trim()!=="Error"){if(i.includes("validate_each_keys"))return[];s.includes("svelte/src/internal")||s.includes("node_modules/.vite")||n.push(i)}}return n}function Zn(e,t){if(!v)throw new Error("invariant(...) was not guarded by if (DEV)");e||fa(t)}var q=null;function ar(e){q=e}var Mt=null;function yn(e){Mt=e}var It=null;function jo(e){It=e}function wt(e,t=!1,r){q={p:q,i:!1,c:null,e:null,s:e,x:null,r:A,l:Cr&&!t?{s:null,u:null,$:[]}:null},v&&(q.function=r,It=r)}function xt(e){var t=q,r=t.e;if(r!==null){t.e=null;for(var n of r)Ta(n)}return e!==void 0&&(t.x=e),t.i=!0,q=t.p,v&&(It=q?.function??null),Wo(e)}function Wo(e={}){return ve(e,Fo,{value:!0}),e}function Lt(){return!Cr||q!==null&&q.l===null}var y=null;function zi(e){y=e}var Xo=0,Ko=[];function ke(e){var t=y;return y=e,Xo+=1,N&&e!==null&&(oe(!1),Ko.push(Xo)),t}function Ae(e){Ko[Ko.length-1]===Xo&&(Ko.pop(),oe(!0)),Xo-=1,y=e}function Zo(e,t,r,n){var o=A,i=t.map(Lt()?Dr:Zr);if(v&&i.forEach((u,p)=>{u.label=t[p].toString().replace("() => ","").replaceAll("$.eager(() => ","$state.eager(").replace(/\$\.get\((.+?)\)/g,(d,h)=>h)}),!D){n(i);return}var s=e.filter(u=>!u.settled);if(s.length>0){var a=Sa(),f=Gi(),_=s.length===1?s[0].promise:Promise.all(s.map(u=>u.promise));_.then(()=>{if((o.f&16384)===0){a(s[0].run.get_batch());try{c()}catch(u){Qe(u,o)}Jn()}}).finally(f)}else c();function c(){if(!e.some(d=>d.failed)){if(r.length===0){n(i);return}var u=r.map(d=>ka(d)),p=null;tt(()=>{for(var d of u)if(Aa(d)){g(d);return}p!==null?R.revalidate_branch(p):p=ue(()=>{try{n([...i,...u])}catch(h){Qe(h,o)}})},65536)}}}function Sa(){var e=A,t=C,r=q,n=R,o=V?y:null;if(v)var i=Mt;return function(a=n){Te(e),ye(t),ar(r),V&&zi(o),a!==null&&(e.f&16384)===0&&qe(a).activate(),v&&(ji(null),yn(i))}}var yl=!1;function Jn(e=!0){yl=!1,Te(null),ye(null),ar(null),V&&zi(null),e&&R?.deactivate(),v&&(ji(null),yn(null))}var Jo=null;function Gi(){var e=A,t=e.b,r=qe(R);return r.increment(e),t?.update_effect_pending(1),()=>{t?.update_effect_pending(-1),qe(r).decrement(e)}}function qe(e){for(;e.merged!==null;)e=e.merged;return e}function Na(e){return"{".concat(e.toString().replace(/^async \(\) => /,"").replace(/^\(/,"").replace(/\$\.get\((.+?)\)/g,(t,r)=>r).replace(/\$\.track_reactivity_loss\((.+?)\)\(\)/g,(t,r)=>r).replace(/\)$/,""),"}")}var dt=null;function ji(e){dt=e}var eo=new Set;function Dr(e){var t=2050;A!==null&&(A.f|=524288);let r={ctx:q,deps:null,dv:null,edges:null,effects:null,equals:Uo,f:t,fn:e,reactions:null,rv:0,v:J,wv:0,parent:A,ac:null};return v&&Ot&&(r.created=Dt("created at")),r}var Ft=Symbol("obsolete");function ka(e,t,r,n){var o=vt(J);o.f|=4194304,v&&(o.label=t??Na(e));var i=new Set,s=Jo,a=s&&R,f=s&&[];function _(c=!1){var u=f;if(u!==null){f=c?null:[],c&&(a=null);for(let p of u)p()}}return Wi(()=>{var c=A;v&&(dt={effect:c,effect_deps:new Set,warned:!1});var u=Lo();try{var p=e();if(p===J)return;var d=Promise.resolve(p),h=at?.signal;d.then(b=>{Jn(),h?.aborted||u.resolve(b)},b=>{Jn(),!(h?.aborted||b===mn&&s===null)&&u.reject(b===mn?Ft:b)})}catch(b){u.reject(b)}if(v){if(dt){if(c.deps!==null)for(let b=0;b<st;b+=1)dt.effect_deps.add(c.deps[b]);if(ne!==null)for(let b=0;b<ne.length;b+=1)dt.effect_deps.add(ne[b])}dt=null}var w=R,m=Gi();w.async_deriveds.get(c)?.reject(Ft),i.add(u),w.async_deriveds.set(c,u);let E=(b,k=void 0)=>{if(v&&(Zn(Q===null,"Batch is currently active"),dt=null),f!==null&&k!==Ft&&(a??(a=w),qe(w)!==qe(a))){f.push(()=>{var $=(c.f&16384)!==0||(w.linked?w.async_deriveds.get(c)!==u:!qe(w).linked);E(b,$?Ft:k)});return}if(m(),i.delete(u),k){if(f!==null&&a!==null&&(i.size>0||k===Ft)&&qe(a)===qe(w)&&qe(w).async_deriveds.get(c)===u){a=null,_();return}else if(k===Ft)return}var x=o.equals(b)&&!k&&(o.f&8388608)===0;qe(w).capture(o,k??b,x,!!k),s!==null&&(s.switch(w),s.continued.push(()=>_(!0)),s=null),n?.(k),n=void 0,v&&r!==void 0&&!o.equals(b)&&(eo.add(o),setTimeout(()=>{eo.has(o)&&(c.f&16384)===0&&(na(o.label,r),eo.delete(o))}))};u.promise.then(E,b=>E(null,b||"unknown"))}),Re(()=>{n?.(Ft),n=void 0;for(let c of i)c.reject(Ft);f!==null&&queueMicrotask(()=>_(!0))}),o}function Aa(e){return(I?.get(e)??e).v===J}function pt(e){let t=Dr(e);return D||ei(t),t}function Zr(e){let t=Dr(e);return t.equals=Go,t}function bl(e){var t=e.effects;if(t!==null){e.effects=null;for(var r=0;r<t.length;r+=1)_e(t[r])}}var Ki=[];function $n(e){var t=A,r=e.parent;if(!it&&r!==null&&e.v!==J&&(r.f&24576)!==0)return oa(),Or(e),e.v;v&&ir.call(Ki,e)&&ca(),Te(r);var n=fr;v&&(Xi(new Set),Ki.push(e));try{return bl(e),Ji(e)}finally{Te(t),v&&(Xi(n),Ki.pop())}}function Tn(e){var t=e;if(Mr(t)){var r=Q?.records,n=r?.get(t);n!==void 0&&to(n.deps,n.dv)?(r.delete(t),ri(t,n)):$n(t)}}function Sn(e){var t=ot,r=t.get(e);if(r!==void 0||rt!==null&&(e.f&512)===0&&(r=Ca(e),r!==void 0))return r;var n=kn,o=Q,i=I.get(e),s=i??e,a=i===void 0?(e.f&67108864)!==0:i.assigned,f=o.get_record(e);return a&&!ti((f??e).deps,s.wv)?r=s:f!==void 0&&to(f.deps,f.dv)?r=f:i===void 0&&!a&&e.dv!==null&&to(e.deps,e.dv)?r=e:($n(e),r=o.records?.get(e)??e),(e.f&512)!==0?t.set(e,r):rt!==null&&Oa(e,r,n),r}function Ra(e){if(e.effects!==null)for(let t of e.effects)(t.teardown||(t.f&134217728)!==0)&&(t.teardown?.(),no(t),t.fn!==null&&(t.teardown=He),oo(t),ro(t))}function Zi(e){if(e.effects!==null)for(let t of e.effects)t.teardown&&t.fn!==null&&Zt(t)}var Ce=null,Jr=null,R=null,ni=null,se=null;function _i(e){se=e}function fo(e){var t=se={reverted_values:new Map(se?.reverted_values),derived_cache:new Map,parent:se};for(let[r,n]of e??[])t.reverted_values.set(r,n);return t}function cs(e){for(var t=se;t!==null;t=t.parent)t.reverted_values.delete(e),t.derived_cache.clear()}var I=null,ot=null,Q=null,es=null,oi=new Set,Lr=new Set,Xr=!1,rn=null,so=null,Da=0,ao=new Set,Qr=null,Qi=0,$l=1,ii=null,Ma=0,ts=[],li=[];function Fa(e){for(let t=li.length-1;t>=0;t--)e.wv>=li[t]&&ts[t].push(e)}var lo,uo,ze,Yt,Nn,Bt,Ge,ur,Ir,co,tn,S,rs,An,Pa,ns,Ya,os,Ba,Ha,is,ss,ai,Pt,Va,as,fi,fs,qa,io,ui=class ui{constructor(){F(this,S);L(this,"id",$l++);L(this,"started",!1);L(this,"linked",!0);L(this,"prev",null);L(this,"next",null);L(this,"async_deriveds",new Map);L(this,"current",new Map);L(this,"previous",new Map);L(this,"records",null);L(this,"folded",[]);F(this,lo,null);F(this,uo,null);F(this,ze,new Map);F(this,Yt,[]);F(this,Nn,null);F(this,Bt,new Map);F(this,Ge,[]);F(this,ur,new Set);F(this,Ir,new Set);L(this,"is_fork",!1);L(this,"merged",null);L(this,"merge_requests",new Set);F(this,co,!1);F(this,tn,!1);Jr===null?Ce=Jr=this:(Jr.next=this,this.prev=Jr),Jr=this}is_skipped(t){for(var r=t;r!==null;r=r.parent)if(T(this,S,An).call(this,r))return!0;return!1}is_blocked_by(t,r=null){if(!D)return!1;for(var n=t;n!==null&&n!==r;n=n.parent)if(T(this,S,An).call(this,n)||(n.f&16512)===128&&n.b.is_pending)return!1;return n===r}is_boundary_ready(t){if(!D)return!0;for(var r=t;r!==null;r=r.parent)if((r.f&24576)!==0||T(this,S,An).call(this,r))return!1;for(var n=Ce;n!==null;n=n.next)if(!(n!==this&&!l(n,co))){for(let o of l(n,ze).keys())if(this.is_blocked_by(o,t))return!1}return!0}skip_effect(t){l(this,ur).add(t),l(this,Ir).delete(t)}unskip_effect(t){(l(this,ur).delete(t)||!l(this,Ir).has(t)&&((t.f&33554432)!==0||this.folded.some(r=>l(r,ur).has(t))))&&this.revalidate_branch(t),l(this,Ir).add(t)}get has_skipped_branches(){return l(this,ur).size>0}unskip_new_effect(t){l(this,Ir).add(t)}revalidate_branch(t){for(var r=t.first;r!==null;r=r.next){var n=r.f;(n&24576)===0&&!T(this,S,An).call(this,r)&&((n&131168)===0&&r.fn!==null&&this.schedule(r,4096),this.revalidate_branch(r))}}capture(t,r,n,o=!1,i=null){var s=this.previous.get(t),a=Al(this,t);s===void 0&&(s=a?.previous.get(t),s===void 0&&(t.v!==J||(t.f&4194306)===0)&&(s={v:t.v,wv:t.wv,e:(t.f&8388608)!==0,assigned:(t.f&67108864)!==0}),s!==void 0&&this.previous.set(t,s)),it?cs(t):s!==void 0&&(se?.reverted_values.set(t,s),se?.derived_cache.clear());var f={v:r,wv:n?t.wv:vo(),e:o,assigned:(t.f&2)!==0,async:(t.f&4194304)!==0};this.current.set(t,f),si&&(en??(en=new Set)).add(t),I?.set(t,f),n&&po(),ot?.delete(t),!this.is_fork&&a!==null&&a.previous.set(t,f),!this.is_fork&&!n&&a===null&&Nl(t,f),n||(Qr=null,Qi=0,this.mark(t,2048,i),Qr=null,us&&fr.size>0&&di===0&&_s())}deactivate(){R=ni=I=ot=Q=null}flush(){var r;var t=fo(this.previous);try{if(T(this,S,ns).call(this),oi.size>0)for(let n of oi)oi.delete(n),n.linked&&!l(n,tn)&&T(r=n,S,ns).call(r)}finally{if(Da=0,es=null,rn=null,so=null,se=t.parent,this.deactivate(),v){for(let n of ao)n.updated=null;ao.clear()}}}discard(){T(this,S,as).call(this,l(this,uo));for(let t of this.async_deriveds.values())t.reject(Ft);T(this,S,io).call(this),l(this,Nn)?.resolve()}commit_writes(){D&&(P(this,co,!0),T(this,S,Va).call(this),this.linked&&this.prev!==null&&T(this,S,qa).call(this))}increment(t){if(D){var r=l(this,ze).get(t)??0;l(this,ze).set(t,r+1)}}decrement(t){D&&(l(this,Yt).push(t),!l(this,tn)&&(P(this,tn,!0),Me(()=>{P(this,tn,!1),this.linked&&this.flush()})))}oncommit(t){(l(this,lo)??P(this,lo,new Map)).set(t,_r?.size?_r:null)}ondiscard(t){(l(this,uo)??P(this,uo,new Map)).set(t,_r?.size?_r:null)}settled(){return(l(this,Nn)??P(this,Nn,Lo())).promise}static ensure(){if(R===null){let t=R=new ui;ni===null&&!Xr&&Me(()=>{t.started||t.flush()})}return R}activate(){var t;if(R=this,Q=this,ii!==this.id&&(ii=null),!D){I=ot=null;return}if(this.folded=[],!this.is_fork&&this.prev===null&&this.next===null){I=ot=null;return}I=new Map(this.current),ot=new Map;for(let r=Ce;r!==null;r=r.next)if(!(r===this||r.is_fork))if(r.id<this.id&&T(t=r,S,is).call(t,this))this.folded.push(r);else for(let[n,o]of r.previous)!I.has(n)&&((n.f&2)!==0||!n.equals(o.v))&&I.set(n,o)}get_record(t){for(var r=this.records?.get(t),n=this.folded.length;r===void 0&&n--;)r=this.folded[n].records?.get(t);return r}mark(t,r,n=null){var o=t.reactions;if(o!==null){var i=Lt(),s=o.length;if(Qi+=s,Qi>1e5&&Qr===null&&(Qr=new Set),Qr!==null){if(Qr.has(t))return;Qr.add(t)}for(var a=0;a<s;a++){var f=o[a],_=f.f;if(!(!i&&f===A)){var c=(_&2048)===0;if(us&&(_&131072)!==0)this.is_fork||(c&&ie(f,r),fr.add(f));else if((_&2)!==0){c&&ie(f,r);var u=f;ot?.delete(u),this.mark(u,4096,n)}else if(c){var p=f;(_&16)!==0&&lr!==null&&(ie(p,r),lr.add(p)),n!==null?(ie(p,r),n.push(p)):this.schedule(p,r)}}}}}schedule(t,r){if(es=t,ni===this||!this.started&&!this.is_fork&&t===C){T(this,S,fi).call(this,t,r);return}if(!this.started&&!this.is_fork&&this.prev===null&&this.next===null&&Q===null){T(this,S,fi).call(this,t,r);return}(t.f&2097152)===0&&(r=4096),T(this,S,ai).call(this,t,r)}};lo=new WeakMap,uo=new WeakMap,ze=new WeakMap,Yt=new WeakMap,Nn=new WeakMap,Bt=new WeakMap,Ge=new WeakMap,ur=new WeakMap,Ir=new WeakMap,co=new WeakMap,tn=new WeakMap,S=new WeakSet,rs=function(){if(!D)return!1;if(this.is_fork)return!0;for(let t of l(this,ze).keys())if(this.is_blocked_by(t))return!0;return!1},An=function(t){return l(this,ur).has(t)||(t.f&33554432)!==0&&!l(this,Ir).has(t)},Pa=function(t){var r=[];for(let s of l(this,Ge))if(!((s.f&24576)!==0||(s.f&6144)===0)){for(var n=s,o=!1;n.parent!==null;){n=n.parent;var i=n.f;if((i&96)!==0){if(n.wv===t){o=!0;break}n.wv=t}}o||r.push(n)}return P(this,Ge,[]),r},ns=function(){var r;for(var t=this;t!==null;)t=T(r=t,S,Ya).call(r)},Ya=function(){var b,k;if(R=ni=this,l(this,Yt).length>0){for(let x of l(this,Yt)){var t=l(this,ze).get(x)??0;t<=1?l(this,ze).delete(x):l(this,ze).set(x,t-1)}l(this,Yt).length=0}if(se?.derived_cache.clear(),D&&this.started&&ii!==this.id&&T(this,S,os).call(this,this.current.keys()),this.started=!0,ii=this.id,l(this,Bt).size>0){for(let[x,$]of l(this,Bt))T(this,S,fi).call(this,x,$);l(this,Bt).clear()}if(v)for(let x of this.current.keys())ao.add(x);this.activate();for(var r=rn=[],n=[],o=so=[],i=Ma+1;l(this,Ge).length>0;){Da++>1e3&&(T(this,S,io).call(this),Sl());var s=++Ma,a=T(this,S,Pa).call(this,s);ts.push(a),li.push(s);try{for(let x=0;x<a.length;x++){var f=a[x];(f.f&16384)===0&&T(this,S,Ba).call(this,f,r,n,s)}}catch(x){let $=T(this,S,rs).call(this);if($)T(this,S,Pt).call(this,n),T(this,S,Pt).call(this,r),T(this,S,Pt).call(this,l(this,Ge)),T(this,S,Pt).call(this,o);else{for(let Y of l(this,Ge))ie(Y,1024);for(let Y of o)ie(Y,1024)}P(this,Ge,[]);for(let Y of a)ls(Y,0);throw $||this.discard(),x}finally{ts.pop(),li.pop()}if(l(this,Ge).length>0){for(let x of n)l(this,Ge).push(x);for(let x of r)l(this,Ge).push(x);n.length=0,r.length=0}}if(R=null,o.length>0){var _=ui.ensure();for(let x of o)(x.f&1024)===0&&_.schedule(x,4096)}if(rn=null,so=null,this.merge_requests.size>0){let x=Array.from(this.merge_requests,qe).filter($=>$!==this&&$.linked&&!$.is_fork).sort(($,Y)=>$.id-Y.id);if(this.merge_requests.clear(),x.length>0){T(this,S,Pt).call(this,n),T(this,S,Pt).call(this,r);for(var c=this,u=x.length;u--;){var p=x[u];p!==c&&(T(b=p,S,ss).call(b,c),c=p)}return c}}if(T(this,S,rs).call(this)){T(this,S,Pt).call(this,n),T(this,S,Pt).call(this,r);for(let x of l(this,ur))ls(x,i);return o.length>0?R:null}let d=T(this,S,Ha).call(this);if(d)return T(this,S,Pt).call(this,n),T(this,S,Pt).call(this,r),T(k=d,S,ss).call(k,this),d;if(D&&Lr.size>0)for(let x of Lr)x.is_ready(this)&&(x.reveal(),x.queue_effects(r));T(this,S,fs).call(this,!0),T(this,S,as).call(this,l(this,lo));var h=si,w=en;try{si=!0;var m=La(n);V&&Ia!==null&&Ia(),La(r,m)}finally{si=h,en=w}l(this,Nn)?.resolve();var E=R;if(l(this,ze).size===0&&(l(this,Ge).length===0||E!==null)&&T(this,S,io).call(this),D&&this.commit_writes(),E!==null&&se!==null)for(let[x,$]of se.reverted_values)E.previous.get(x)?.wv!==$.wv&&se.reverted_values.delete(x);return E},os=function(t){if(D){var r=new Set(t),n=new Set;for(let a of r){var o=a.reactions;if(o!==null)for(let f of o){var i=f.f;if((i&2)!==0){(i&1024)!==0&&ie(f,4096),r.add(f);continue}var s=f;n.has(s)||(n.add(s),(i&155648)===0&&!this.is_skipped(s)&&this.schedule(s,4096))}}}},Ba=function(t,r,n,o){t.wv=o-1;for(var i=t.first;i!==null;){var s=i.f,a=(s&96)!==0,f=a&&i.wv<o,_=f||(s&139264)!==0||T(this,S,An).call(this,i);if(!_&&i.fn!==null){a?(s&64)!==0&&(i.wv=o-1):(s&4)!==0?r.push(i):D&&(s&16777224)!==0?n.push(i):Mr(i)&&Zt(i);var c=i.first;if(c!==null){i=c;continue}}for(;i!==null;){var u=i.next;if(u!==null){i=u;break}i=i.parent}}},Ha=function(){for(var t=this.prev;t!==null;t=t.prev)if(!t.is_fork&&T(this,S,is).call(this,t))return t;return null},is=function(t){for(let r of this.current.keys())if(t.current.has(r))return!0;return!1},ss=function(t){var o;v&&Zn(l(t,Ge).length===0,"Batch has scheduled effects");for(let i of t.merge_requests)this.merge_requests.add(i);t.merge_requests.clear();for(let[i,s]of t.current){if(!this.previous.has(i)){let a=t.previous.get(i);a&&this.previous.set(i,a)}this.current.set(i,s)}for(let[i,s]of t.async_deriveds){let a=this.async_deriveds.get(i);a&&a!==s&&s.promise.then(a.resolve,a.reject),this.async_deriveds.set(i,s)}for(let[i,s]of t.records??[])if((i.f&16)===0){var r=this.records?.get(i);(this.records??(this.records=new Map)).set(i,s),t.records?.delete(i),_o(i,r)}if(t.async_deriveds.clear(),l(t,ze).size>0){for(let[i,s]of l(t,ze))l(this,ze).set(i,(l(this,ze).get(i)??0)+s);l(t,ze).clear()}if(l(t,Yt).length>0){for(let i of l(t,Yt))l(this,Yt).push(i);l(t,Yt).length=0}if(l(t,Bt).size>0){for(let[i,s]of l(t,Bt))T(this,S,ai).call(this,i,s);l(t,Bt).clear()}let n=()=>t.discard();this.oncommit(n),this.ondiscard(n),t.merged=this,T(o=t,S,io).call(o)},ai=function(t,r){(r===2048||l(this,Bt).get(t)!==2048)&&l(this,Bt).set(t,r)},Pt=function(t){for(var r=0;r<t.length;r+=1){var n=t[r],o=n.f&6144;o!==0&&(T(this,S,ai).call(this,n,n.dv===null?4096:o),ie(n,1024))}},Va=function(){var i;if(D){for(let s=Ce;s!==null;s=s.next)if(s!==this){var t=s.id<this.id,r=[];for(let[a,f]of this.current){var n=s.current.get(a);if(n!==void 0)if(t&&f.v!==n.v&&!n.async)s.current.set(a,f);else continue;r.push(a)}if(!(!s.started||s.current.size===0)){var o=!0;for(let a of s.current.keys())if(!this.current.has(a)){o=!1;break}o&&t?s.discard():r.length>0&&(v&&Zn(l(s,Ge).length===0,"Batch has scheduled effects"),T(i=s,S,os).call(i,r),oi.add(s))}}this.current.clear(),this.previous.clear()}},as=function(t){t===null||t.size===0||(re(()=>{for(let[n,o]of t){if(o===null){n(this);continue}var r=fo();for(let[i,s]of o)r.reverted_values.has(i)&&r.reverted_values.set(i,s);try{n(this)}finally{se=r.parent}}}),t.clear())},fi=function(t,r){(t.f&2048)===0&&ie(t,r),l(this,Ge).push(t)},fs=function(t=!1){var r=this.records;if(r!==null){this.records=null;for(let[o,i]of r){if((o.f&16386)===0){var n=(o.f&4194304)!==0&&ci(i)&&!ci(o);if(t&&!n&&(ri(o,i),(o.f&4194304)!==0))for(let s=Ce;s!==null;s=s.next)s!==this&&!s.records?.has(o)&&s.async_deriveds.get(o)?.reject(Ft);Ga(o)}_o(o,i)}}},qa=function(){if(D){var t=this.prev,r=Ce;t.next=this.next,this.next===null?Jr=t:this.next.prev=t,this.prev=null,this.next=r,r.prev=Ce=this,this.id=r.id-1}},io=function(){if(this.linked){var t=this.prev,r=this.next;t===null?Ce=r:t.next=r,r===null?Jr=t:r.prev=t,this.linked=!1,T(this,S,fs).call(this)}};var je=ui,Ia=null;function Tl(){for(var e=C??A;e!==null&&(e.f&64)!==0;)e=e.parent;return e!==null&&(e.f&4)===0||rn!==null||Jo!==null||R?.is_fork||it}function Cn(e){return(v||D)&&Tl()&&(v&&ia(),D)?e?.():Ua(e)}function Ua(e){var t=Xr,r=Q!==R?Q:null;Xr=!0;try{var n;for(e&&(Ua(),n=e());;){if(Ea(),R===null)return n;R.flush()}}finally{Xr=t,Q=r}}function Sl(){if(v){var e=new Map;for(let r of R.current.keys())for(let[n,o]of r.updated??[]){var t=e.get(n);t||(t={error:o.error,count:0},e.set(n,t)),t.count+=o.count}for(let r of e.values())r.error&&console.error(r.error)}try{da()}catch(r){v&&ve(r,"stack",{value:""}),Qe(r,es)}}var si=!1,en=null,lr=null,_r=null;function kl(e){if((e.f&32772)!==4)return!1;for(var t=e.b;t!==null;t=t.parent)if(t.is_pending)return t.defer_effect(e),!0;return!1}function La(e,t=null){var r=e.length;if(r===0)return t;for(var n=0;n<r;){var o=e[n++];if((o.f&24576)===0&&!R?.is_skipped(o)&&!kl(o)&&Mr(o)){lr=new Set;var i=Rn;if(Zt(o),o.edges===null&&o.first===null&&o.nodes===null&&o.teardown===null&&o.ac===null&&pi(o),lr?.size>0){var s=se;t!==null&&fo(t);var a=_r;_r=new Map(t);try{for(let _ of lr){if((_.f&24576)!==0||R?.is_skipped(_))continue;let c=[_],u=_.parent;for(;u!==null;)lr.has(u)&&(lr.delete(u),c.push(u)),u=u.parent;for(let p=c.length-1;p>=0;p--){let d=c[p];(d.f&24576)!==0||R?.is_skipped(d)||Zt(d)}}}finally{_r=a,lr?.clear(),se=s}}if(Rn!==i&&R!==null&&en!==null)for(let _ of en){var f=R.current.get(_);f!==void 0&&f.wv>i&&(t??(t=new Map)).set(_,f)}}en?.clear()}return lr=null,t}function Al(e,t){for(var r=e.next;r!==null&&(r.is_fork||!r.current.has(t));)r=r.next;return r}function Nl(e,t){po(),e.v=t.v,e.wv=t.wv,e.f=t.e?e.f|8388608:e.f&-8388609,(e.f&2)!==0&&(e.f|=67108864,Or(e))}var On=!1;function za(e){var t=I,r=ot,n=Q;I=ot=Q=null;try{return e()}finally{I=t,ot=r,Q=n}}function ls(e,t){if(!(t!==0&&(e.f&32)!==0&&e.wv<t)){ie(e,1024);for(var r=e.first;r!==null;)ls(r,t),r=r.next}}var mo=null;function St(e,t){return e.label=t,vi(e.v,t),e}function vi(e,t){var r;try{r=e?.[Po]}catch{return e}return r?.call(e,t),e}var fr=new Set;function Xi(e){fr=e}var di=0;function ja(){di++}function Wa(){--di===0&&fr.size>0&&_s()}function vt(e,t){var r={f:0,v:e,reactions:null,equals:Uo,rv:0,wv:0};return v&&Ot&&(r.created=t??Dt("created at"),r.updated=null,r.set_during_effect=!1,r.trace=null),r}function Pr(e,t){let r=vt(e,t);return ei(r),r}function Yr(e,t=!1,r=!0){var o;let n=vt(e);return t||(n.equals=Go),Cr&&r&&q!==null&&q.l!==null&&((o=q.l).s??(o.s=[])).push(n),n}function ho(e){C!==null&&(!ft||(C.f&131072)!==0)&&Lt()&&(C.f&4325394)!==0&&(kt===null||!kt.has(e))&&wa()}function pr(e,t,r=!1){return ho(e),vr(e,t,r)}function vr(e,t,r=!1){let n=r?Jt(t):t;return v&&vi(n,e.label),Br(e,n,so)}function Br(e,t,r=null){var n=e.equals(t)&&(e.f&8388608)===0,o=I?.get(e);if(!n||o!==void 0&&(o.e||!e.equals.call(o,t))){var i=je.ensure();if((e.f&67110914)===2050&&$n(e),i.capture(e,t,n,!1,r),v){if(Ot||A!==null){e.updated??(e.updated=new Map),ao.add(e);let s=(e.updated.get("")?.count??0)+1;if(e.updated.set("",{error:null,count:s}),Ot||s>5){let a=Dt("updated at");if(a!==null){let f=e.updated.get(a.stack);f||(f={error:a,count:0},e.updated.set(a.stack,f)),f.count++}}}A!==null&&(e.set_during_effect=!0)}Lt()&&A!==null&&(A.f&1024)!==0&&(A.f&96)===0&&(yt===null?Ka([e]):yt.push(e))}else it&&cs(e);return t}function _s(){za(Ol)}function Ol(){for(let e of fr){(e.f&1024)!==0&&ie(e,4096);let t;try{t=Mr(e)}catch{t=!0}t&&Zt(e)}fr.clear()}function vs(e){vr(e,e.v+1)}var Dl=/^[a-zA-Z_$][a-zA-Z_$0-9]*$/;function ms(e){return(I?.get(e)??e).v}function Xa(e){var t=it&&!On&&e.wv<=Mn?se?.reverted_values.get(e):void 0;return(t??I?.get(e)??e).v}function Jt(e){if(typeof e!="object"||e===null||_t in e||Fo in e)return e;let t=vn(e);if(t!==Li&&t!==ea)return e;var r=new Map,n=or(e),o=Pr(0),i=v&&Ot?Dt("created at"):null,s=Hr,a=p=>{if(Hr===s)return p();var d=C,h=Hr;ye(null),hs(s);var w=p();return ye(d),hs(h),w};n&&(r.set("length",Pr(e.length,i)),v&&(e=Il(e)));var f="";let _=!1;function c(p){if(!_){_=!0,f=p,St(o,"".concat(f," version"));for(let[d,h]of r)St(h,go(f,d));_=!1}}var u=(p,d)=>a(()=>{var h=d?.writable?d.value:J,w=Pr(h,i);try{w.v=Jt(h)}catch{}return v&&St(w,go(f,p)),w});return new Proxy(e,{defineProperty(p,d,h){(!("value"in h)||h.configurable===!1||h.enumerable===!1||h.writable===!1)&&ha(),ho(o);var w=r.get(d);return w===void 0?a(()=>{var m=Pr(h.value,i);return r.set(d,m),v&&typeof d=="string"&&St(m,go(f,d)),m}):vr(w,h.value,!0),!0},deleteProperty(p,d){ho(o);var h=r.get(d);return h===void 0&&d in p&&(h=u(d,Be(p,d)),r.set(d,h)),h!==void 0&&(vr(h,J),vs(o)),!0},get(p,d,h){if(d===_t)return e;if(v&&d===Po)return c;var w=r.get(d),m=d in p;if(w===void 0&&(!m||Be(p,d)?.writable)&&(w=a(()=>{var b=Jt(m?p[d]:J),k=Pr(b,i);return v&&St(k,go(f,d)),k}),r.set(d,w)),w!==void 0){var E=g(w);return E===J?void 0:E}return Reflect.get(p,d,h)},getOwnPropertyDescriptor(p,d){this.has?.(p,d);var h=Reflect.getOwnPropertyDescriptor(p,d),w=r.get(d);if(w!==void 0){var m=g(w);if(m===J)return;if(h&&"value"in h)h.value=m;else return{enumerable:!0,configurable:!0,value:m,writable:!0}}return h},has(p,d){if(d===_t)return!0;var h=r.get(d),w=h===void 0&&Reflect.has(p,d);if(h!==void 0||(A!==null||C!==null)&&(!w||Be(p,d)?.writable)){h===void 0&&(h=a(()=>{var E=w?Jt(p[d]):J,b=Pr(E,i);return v&&St(b,go(f,d)),b}),r.set(d,h));var m=g(h);return m!==J}return w},set(p,d,h,w){ho(o);var m=r.get(d),E=d in p;if(n&&d==="length")for(var b=h;b<ms(m);b+=1){var k=r.get(b+"");k===void 0&&b in p&&(k=u(b+"",Be(p,b)),r.set(b+"",k)),k!==void 0&&vr(k,J)}var x=Be(p,d);if(m===void 0)(!E||x?.writable)&&(m=u(d,x),vr(m,Jt(h)),r.set(d,m));else{E=ms(m)!==J;var $=a(()=>Jt(h));vr(m,$)}if(x?.set&&x.set.call(w,h),!E){if(n&&typeof d=="string"){var Y=r.get("length"),be=Number(d);Number.isInteger(be)&&be>=ms(Y)&&vr(Y,be+1)}vs(o)}return!0},ownKeys(p){g(o);var d=Reflect.ownKeys(p).filter(m=>{var E=r.get(m);return E===void 0||Xa(E)!==J});for(var[h,w]of r)Xa(w)!==J&&!(h in p)&&d.push(h);return d},setPrototypeOf(){ga()}})}function go(e,t){return typeof t=="symbol"?"".concat(e,"[Symbol(").concat(t.description??"",")]"):Dl.test(t)?"".concat(e,".").concat(t):/^\d+$/.test(t)?"".concat(e,"[").concat(t,"]"):"".concat(e,"['").concat(t,"']")}function mi(e){try{if(e!==null&&typeof e=="object"&&_t in e)return e[_t]}catch{}return e}var Ml=new Set(["copyWithin","fill","pop","push","reverse","shift","sort","splice","unshift"]);function Il(e){return new Proxy(e,{get(t,r,n){var o=Reflect.get(t,r,n);return Ml.has(r)?function(...i){ja();try{return o.apply(this,i)}finally{Wa()}}:o}})}function Za(){let e=Array.prototype,t=Array.__svelte_cleanup;t&&t();let{indexOf:r,lastIndexOf:n,includes:o}=e;e.indexOf=function(i,s){let a=r.call(this,i,s);if(a===-1){for(let f=s??0;f<this.length;f+=1)if(mi(this[f])===i){Vo("array.indexOf(...)");break}}return a},e.lastIndexOf=function(i,s){let a=n.call(this,i,s??this.length-1);if(a===-1){for(let f=0;f<=(s??this.length-1);f+=1)if(mi(this[f])===i){Vo("array.lastIndexOf(...)");break}}return a},e.includes=function(i,s){let a=o.call(this,i,s);if(!a){for(let f=0;f<this.length;f+=1)if(mi(this[f])===i){Vo("array.includes(...)");break}}return a},Array.__svelte_cleanup=()=>{e.indexOf=r,e.lastIndexOf=n,e.includes=o}}var gs,Ja,ws,Qa=Ui,ef=Ui;function tf(){if(gs===void 0){gs=window,Ja=document;var e=Element.prototype,t=Node.prototype,r=Text.prototype;Qa=Be(t,"firstChild").get,ef=Be(t,"nextSibling").get,Fi(e)&&(e[jn]=void 0,e[Yi]=null,e[Bi]=void 0,e.__e=void 0),Fi(r)&&(r[Wn]=void 0),v&&(ws=/Firefox/.test(navigator.userAgent),ve(e,"__svelte_meta",{value:null,enumerable:!1,writable:!0,configurable:!0}),Za())}}function xs(e){return y?y.createText(e):document.createTextNode(e)}function In(){return y?y.createText(""):document.createTextNode("")}function We(){return y?y.createComment(""):document.createTextNode("")}function Oe(e){return y?y.getFirstChild(e):Qa.call(e)}function ge(e){return y?y.getNextSibling(e):ef.call(e)}function ee(e,t){if(!N)return Oe(e);var r=Oe(O);if(r===null)r=te(O,In());else if(t&&me(r)!==Ar){var n=In();return Pe(r,n),W(n),n}return t&&bo(r),W(r),r}function mr(e,t=!1){if(!N){var r=Oe(e);return Ll(r)&&Je(r)===""?ge(r):r}if(t){if(me(O)!==Ar){var n=In();return O&&Pe(O,n),W(n),n}bo(O)}return O}function ae(e,t=!1){if(!N)return Oe(e);var r=ee(e,t);return j(e),r}function z(e,t=1,r=!1){let n=N?O:e;for(var o;t--;)o=n,n=ge(n);if(!N)return n;if(r){if(me(n)!==Ar){var i=In();return n===null?o&&Fl(o,i):Pe(n,i),W(i),i}bo(n)}return W(n),n}function wo(e){if(y){for(var t=y.getFirstChild(e);t!==null;){var r=y.getNextSibling(t);y.remove(t),t=r}return}e.textContent=""}function xo(){if(!D&&_r===null)return!1;var e=A.f;return(e&32768)!==0}function Qt(e,t,r){return y?y.createElement(e):t==null||t===Bo?r?document.createElement(e,{is:r}):document.createElement(e):r?document.createElementNS(t,e,{is:r}):document.createElementNS(t,e)}function At(){return y?y.createFragment():document.createDocumentFragment()}function yo(e=""){return y?y.createComment(e):document.createComment(e)}function nn(e,t,r=""){if(y){y.setAttribute(e,t,r);return}if(t.startsWith("xlink:")){e.setAttributeNS("http://www.w3.org/1999/xlink",t,r);return}return e.setAttribute(t,r)}function bo(e){if(y||e.nodeValue.length<65536)return;let t=e.nextSibling;for(;t!==null&&me(t)===Ar;)t.remove(),e.nodeValue+=t.nodeValue,t=e.nextSibling}function Ll(e){return y?!!e&&me(e)===Ze:e instanceof Comment}function me(e){if(e!=null){if(y){let t=y.getNodeType(e);return ta[t]}return e.nodeType}}function hi(e){return y?"":e.nodeName}function on(e){return y?y.getLastChild(e):e.lastChild}function Ln(e){return y?y.getParent(e):e.parentNode}function te(e,t){return y?(y.insert(e,t,null),t):e.appendChild(t)}function Pe(e,t){if(y){var r=y.getParent(e);y.insert(r,t,e);return}e.before(t)}function Fl(e,t){if(y){var r=y.getParent(e),n=y.getNextSibling(e);y.insert(r,t,n);return}e.after(t)}function sr(e){if(y){y.remove(e);return}e.remove()}function ys(e,t){return y?(y.remove(t),t):e.removeChild(t)}function rf(e,t){if(y){y.setText(e,t);return}e.nodeValue=t}function Je(e){return y?y.getText(e):e.nodeValue}function Eo(e,t){return y?y.getAttribute(e,t):e.getAttribute(t)}function sn(e,t){if(y){y.removeAttribute(e,t);return}e.removeAttribute(t)}function nf(e,t){return y&&ua("importNode"),document.importNode(e,t)}function of(e,t,r){e.classList.toggle(t,r)}var bs=new WeakMap;function sf(e){var t=A;if(t===null)return e;if(v&&e instanceof Error&&!bs.has(e)&&bs.set(e,Pl(e,t)),(t.f&32768)===0&&(t.f&4)===0)throw v&&!t.parent&&e instanceof Error&&af(e),e;Qe(e,t)}function Qe(e,t){if(e===gt)throw e;if(!(t!==null&&(t.f&16384)!==0)){for(;t!==null;){if((t.f&128)!==0&&(t.f&33570816)===0){if((t.f&32768)===0)throw e;try{t.b.error(e);return}catch(r){e=r}}t=t.parent}throw v&&e instanceof Error&&af(e),e}}function Pl(e,t){let r=Be(e,"message");if(!(r&&!r.configurable)){for(var n=ws?"  ":"	",o="\n".concat(n,"in ").concat(t.fn?.name||"<unknown>"),i=t.ctx;i!==null;)o+="\n".concat(n,"in ").concat(i.function?.[Tt].split("/").pop()),i=i.p;return{message:e.message+"\n".concat(o,"\n"),stack:e.stack?.split("\n").filter(s=>!s.includes("svelte/src/internal")).join("\n")}}}function af(e){let t=bs.get(e);t&&(ve(e,"message",{value:t.message}),ve(e,"stack",{value:t.stack}))}function Yl(e,t){var r=t.last;r===null?t.last=t.first=e:(r.next=e,e.prev=r,t.last=e)}function hr(e,t){var r=A;if(v)for(;r!==null&&(r.f&131072)!==0;)r=r.parent;r!==null&&(r.f&8192)!==0&&(e|=8192);var n={ctx:q,deps:null,dv:null,edges:null,nodes:null,f:e|2048|512,first:null,fn:t,last:null,next:null,parent:r,b:r&&r.b,prev:null,teardown:null,wv:0,ac:null,r:y};v&&(n.component_function=It);var o=n;if((e&4)!==0)rn!==null?rn.push(n):je.ensure().schedule(n,2048);else if(t!==null){try{Zt(n)}catch(s){throw _e(n),s}o.edges===null&&o.teardown===null&&o.nodes===null&&o.first===o.last&&(o.f&524288)===0&&(o=o.first,(e&16)!==0&&(e&65536)!==0&&o!==null&&(o.f|=65536))}if(o!==null&&(o.parent=r,r!==null&&Yl(o,r),C!==null&&(C.f&2)!==0&&(e&64)===0)){var i=C;(i.effects??(i.effects=[])).push(o)}return n}function Dn(){return C!==null&&!ft}function Re(e){let t=hr(8,null);return ie(t,1024),t.teardown=e,t}function Ta(e){return hr(4,e)}var us=!1;function gi(e){je.ensure();let t=hr(524352,e);return()=>{_e(t)}}function lf(e){je.ensure();let t=hr(524352,e);return(r={})=>new Promise(n=>{r.outro?gr(t,()=>{_e(t),n(void 0)}):(_e(t),n(void 0))})}function Wi(e){return hr(4718592,e)}function lt(e,t=0){return hr(8|t,e)}function Ke(e,t=[],r=[],n=[]){Zo(n,t,r,o=>{hr(8,()=>{e(...o.map(g))})})}function tt(e,t=0){var r=hr(16|t,e);return v&&(r.dev_stack=Mt),r}function ue(e){return hr(524320,e)}function Ts(e){var t=e.teardown;if(t!==null){e.teardown=null;let r=it,n=Mn,o=se,i=C;Es(!0),ye(null);try{t.call(null)}catch(s){Qe(s,e.parent)}finally{Es(r,n),_i(o),ye(i)}}}function ro(e,t=!1){var r=e.first;for(e.first=e.last=null;r!==null;){no(r);var n=r.next;(r.f&64)!==0?cf(r):_e(r,t),r=n}}function uf(e){for(var t=e.first;t!==null;){var r=t.next;(t.f&64)!==0?(pi(t),cf(t)):(t.f&32)===0&&_e(t),t=r}}function cf(e){e.parent=e.prev=e.next=null,Fa(e)}function _e(e,t=!0){var r=!1,n=V?ke(e.r):null;try{(t||(e.f&262144)!==0)&&e.nodes!==null&&e.nodes.end!==null&&(_f(e.nodes.start,e.nodes.end),r=!0),e.f|=33554432,ro(e,t&&!r),oo(e);var o=e.nodes&&e.nodes.t;if(o!==null)for(let s of o)s.stop();Ts(e)}finally{V&&Ae(n)}e.f^=33554432,e.f|=16384;var i=e.parent;i!==null&&i.first!==null&&pi(e),v&&(e.component_function=null),e.next=e.prev=e.teardown=e.ctx=e.deps=e.dv=e.edges=e.fn=e.nodes=e.ac=e.b=e.r=null}function _f(e,t){for(;e!==null;){var r=e===t?null:ge(e);sr(e),e=r}}function pi(e){var t=e.parent,r=e.prev,n=e.next;r!==null&&(r.next=n),n!==null&&(n.prev=r),t!==null&&(t.first===e&&(t.first=n),t.last===e&&(t.last=r))}function gr(e,t,r=!0){var n=[];e.f|=256,df(e,n,!0);var o=()=>{r&&_e(e),t&&t()},i=n.length;if(i>0){var s=se,a=()=>{if(!--i){var _=se;try{s&&(s.derived_cache.clear(),_i(s)),o()}finally{s&&_i(_)}}};for(var f of n)f.out(a)}else o()}function df(e,t,r){if((e.f&8192)===0){e.f^=8192;var n=e.nodes&&e.nodes.t;if(n!==null)for(let a of n)(a.is_global||r)&&t.push(a);for(var o=e.first;o!==null;){var i=o.next;if((o.f&64)===0){var s=(o.f&65536)!==0||(o.f&32)!==0&&(e.f&16)!==0;df(o,t,s?r:!1)}o=i}}}function Fn(e){e.f&=-257,pf(e,!0)}function pf(e,t){if((e.f&256)===0&&(e.f&8192)!==0){e.f^=8192;var r=D&&(e.f&128)!==0&&e.b?.is_pending;((e.f&1024)===0||r)&&je.ensure().schedule(e,4096);for(var n=e.first;n!==null;){var o=n.next,i=(n.f&65536)!==0||(n.f&32)!==0;pf(n,i?t:!1),n=o}var s=e.nodes&&e.nodes.t;if(s!==null)for(let a of s)(a.is_global||t)&&a.in()}}function Pn(e,t){if(e.nodes){var r=V?ke(e.r):null;try{for(var n=e.nodes.start,o=e.nodes.end;n!==null;){var i=n===o?null:ge(n);te(t,n),n=i}}finally{V&&Ae(r)}}}var vf=null;function Yn(e){var t=C,r=A;ye(null),Te(null);try{return e()}finally{ye(t),Te(r)}}var it=!1,Mn=0;function Es(e,t=Rn){it=e,Mn=t}var gf={v:void 0,wv:0,e:!1,assigned:!1},C=null,ft=!1;function ye(e){C=e}var A=null;function Te(e){A=e}var kt=null;function ei(e){C!==null&&(!D&&(C.f&2097152)!==0||(C.f&2)!==0)&&(kt??(kt=new Set)).add(e)}var ne=null,st=0,fn=null,yt=null;function Ka(e){yt=e}var Rn=1,an=0,Hr=an;function hs(e){Hr=e}var er=0,rt=null,kn=0;function po(){er!==0&&(rt?.clear(),kn++)}function ql(){er=0,rt=null}function Ca(e){if(rt!==null){var t=rt.get(e);if(t&&t.entry.wv===t.wv)return t.entry}}function Oa(e,t,r){rt!==null&&r===kn&&rt.set(e,{entry:t,wv:t.wv})}function vo(e=!1){return e||po(),++Rn}function ds(e){return I===null?(Tn(e),e.wv):(e.f&2)!==0?Sn(e).wv:(I.get(e)??e).wv}function to(e,t){if(e!==null){er!==0&&I!==null&&(er+=t.length,er>1e5&&(rt??(rt=new Map)));for(var r=0;r<t.length;r++)if(ds(e[r])!==t[r])return!1}return!0}function ti(e,t,r=null){if(e!==null)for(var n=0;n<e.length;n++){var o=e[n];if((o.f&2)===0){if(ds(o)>t)return!0;continue}var i=o;if(I===null?Tn(o):i=Sn(o),i.wv>t){var s=i===o?(o.f&67108864)!==0:!("dv"in i);if(s)return!0;if(r===null)r=new Set;else if(r.has(i))continue;if(ti(i.deps,t,r))return!0;r.add(i)}}return!1}function ps(e){return(e.f&4194320)!==0&&Q?.get_record(e)||e}function Mr(e){var t=e.f;if((t&6144)===0)return!1;if((t&67108864)!==0){if(ti(e.deps,e.wv))return!0}else{if((t&2048)!==0)return!0;var r=ps(e),n=r.deps,o=r.dv;if(o===null)return!0;if(I===null){var i=er!==0,s=kn;if(i&&(er+=o.length,er>1e5&&(rt??(rt=new Map),(t&512)===0&&rt.get(e)===null)))return!1;for(var a=0,f=o.length;a<f;a++){var _=n[a];if(Tn(_),_.wv!==o[a])return!0}i&&(t&514)===2&&s===kn&&rt?.set(e,null)}else if(!to(n,o))return!0}return(t&512)!==0&&ie(e,1024),!1}function wf(e,t,r){var n=e.reactions;if(n!==null&&!(!D&&kt!==null&&kt.has(e)))for(var o=r===void 0?2048:4096,i=0;i<n.length;i++){var s=n[i];if((s.f&2)!==0){var a=s;if(r??(r=new Set),r.has(a))continue;r.add(a),wf(a,t,r)}else t===s&&je.ensure().schedule(t,o)}}var at=null,Ht=!1;function Vr(e){Ht&&e&&Yn(()=>e.abort(mn))}function _o(e,t,r=!1){if(!(!Ht||!t?.ac)){for(var n=Ce;n!==null;n=n.next)if(n.records?.get(e)===t&&!(r&&(n===Q||Ss(R,n))))return;Vr(t.ac),t.ac=null}}function Ul(e,t){var r=R,n=(t&2)!==0;if(!(n&&it&&!On)){var o=r===null||!r.is_fork;_o(e,Q?.records?.get(e),!0),(n?I===null||o&&ci(e):o)&&Vr(e.ac);for(var i=Ce;i!==null;i=i.next)Ss(r,i)&&_o(e,i.records?.get(e),!0)}}function xf(e){Vr(e.ac),e.ac=at}function ci({deps:e,dv:t}){return t===null||t.some((r,n)=>e[n].wv!==r)}function Ss(e,t){return e!==null&&!e.is_fork&&!t.is_fork&&t.id<e.id&&(I===null||t.previous.size===0||e.folded.includes(t))}function no(e){if(!Ht||(e.f&134217728)===0)return!1;e.f^=134217728,Vr(e.ac),e.ac=null;for(var t=Ce;t!==null;t=t.next){var r=t.records?.get(e);r?.ac&&(Vr(r.ac),r.ac=null)}return!0}function zl(e){return(e&4194304)===0&&(e&32784)!==32784?!1:Q!==null&&Q===R}function Ji(e){let t=R;var r=ne,n=st,o=fn,i=yt,s=C,a=kt,f=q,_=ft,c=Hr,u=e.f;ne=null,st=0,fn=null,yt=null,C=(u&96)===0?e:null,kt=null,ar(e.ctx),ft=!1,Hr=++an;var p=at;at=null,Ht&&(u&134217728)!==0&&Ul(e,u);try{e.f|=2097152;var d=e.fn,h=d();if(e.f|=32768,hf(e,u,h,!1),Lt()&&yt!==null&&!ft&&(ne!==null||st>0)&&(e.f&6146)===0)for(var w=0;w<yt.length;w++)wf(yt[w],e);if(s!==null&&s!==e){if(an++,s.deps!==null)for(let b=0;b<n;b+=1)s.deps[b].rv=an;if(r!==null)for(let b of r)b.rv=an;yt!==null&&(i===null?i=yt:i.push(...yt))}return h}catch(b){var m=b;try{m=sf(b)}finally{hf(e,u,m,m===b)}return m}finally{var E=at?.signal;Ht&&t!==null&&E!==void 0&&E.addEventListener("abort",()=>{if(R!==null){let b=qe(t);b!==R&&b.linked&&!b.is_fork&&R.merge_requests.add(b)}}),e.f^=2097152,ne=r,st=n,fn=o,yt=i,C=s,kt=a,ar(f),ft=_,Hr=c,at=p}}function hf(e,t,r,n){var o=e.deps,i=st+(ne===null?0:ne.length),s=e.dv;if((e.f&16384)!==0){Vr(at);return}if(Ht&&at!==null&&(e.f&134217728)===0&&(Vr(at),at=null),(t&2)!==0&&it&&!On){for(var a=0,f=0;f<i;f++){var _=f<st?o[f]:ne[f-st];a=Math.max(a,kf(_))}gf={v:r,wv:a,e:n,assigned:(t&67108864)!==0};return}if((t&2)!==0&&I===null&&Ce!==null&&Ce.next!==null&&bf(e,t),ne===null&&I===null&&s!==null&&i===o?.length&&e.edges===o&&(t&4194320)===0){for(var c=0;c<i;c++)s[c]=o[c].wv;s.length!==i&&(s.length=i),(t&2)!==0&&yf(e,r,n),Ht&&(e.ac||at)&&xf(e);return}Gl(e,t,i,r,n)}function yf(e,t,r){var n=e.f&-67108865;(r||(n&8388608)!==0||!e.equals(t))&&(e.v=t,e.wv=vo(!0),n=r?n|8388608:n&-8388609),e.f=n,Or(e)}function Gl(e,t,r,n,o){var i=zl(t);if(I!==null&&(t&2)!==0){var s=I.get(e);s!==void 0&&s.wv!==e.wv&&(i=!0)}var a=e.deps,f=a;(ne!==null||st!==a?.length)&&(f=st===0?ne:a.slice(0,st).concat(ne??[]));for(var _=!i&&I===null&&e.dv!==null?e.dv:[],c=0;c<r;c++){var u=f[c];_[c]=jl(u),I!==null&&(t&2)!==0&&(_[c]!==u.wv||(u.f&1026)===2)&&(i=!0)}_.length!==r&&(_.length=r),!i&&I!==null&&(t&2)!==0&&bf(e,t);var p=i||Ef(e),d=Dn()&&(e.f&512)!==0,h=e.edges;if(i&&h!==null){if(ne!==null){e.edges=h=h.slice();for(u of ne)ir.call(h,u)||(h.push(u),d&&(u.reactions??(u.reactions=[])).push(e))}}else if(!p&&h===a){if(h!==null)for(c=st;c<h.length;c++)wi(e,h[c]);if(d&&ne!==null)for(u of ne)(u.reactions??(u.reactions=[])).push(e);e.edges=f}else{var w=new Set(f);if(p)for(var m=Ce;m!==null;m=m.next)for(u of m.records?.get(e)?.deps??[])w.add(u);var E=p?Array.from(w):f;for(u of h??[])w.delete(u)||wi(e,u);if(d)for(u of w)(u.reactions??(u.reactions=[])).push(e);e.edges=E}if(i){var b=Q;(b.records??(b.records=new Map)).set(e,(t&2)!==0?{deps:f,dv:_,v:n,e:o,wv:Wl(e,b,n,o),ac:at}:{deps:f,dv:_,ac:at})}else e.deps=f,e.dv=_,Ht&&(e.ac||at)&&xf(e),(t&2)!==0&&(yf(e,n,o),Q?.records?.delete(e))}function bf(e,t){var r=e.dv;if(!(r===null||r.length===0||(t&67108864)!==0)){for(var n,o=Ht?e.ac:null,i=o!==null&&R!==null&&R.is_fork&&!o.signal.aborted,s=Ce;s!==null;s=s.next)s!==Q&&!s.records?.has(e)&&(o===null||i||Ss(R,s))&&(n??(n={deps:e.deps,dv:r.slice(),v:e.v,wv:e.wv,e:(t&8388608)!==0}),(s.records??(s.records=new Map)).set(e,n));i&&n!==void 0&&(n.ac=o,e.ac=null)}}function jl(e){if(I===null)return e.wv;if((e.f&2)!==0){var t=ot,r=t.get(e);return r!==void 0?r.wv:fn?.get(e)??-1}return(I.get(e)??e).wv}function Wl(e,t,r,n){if(!n){var o=t.get_record(e);if(o!==void 0&&!o.e&&e.equals.call(o,r))return o.wv;if((e.f&8388608)===0&&e.equals(r))return e.wv}return vo(!0)}function ri(e,t){if(e.deps=t.deps,e.dv=(e.f&2)!==0?t.dv.slice():t.dv,(e.f&2)!==0){var r=e;r.v=t.v,r.wv=t.wv,r.f=(t.e?r.f|8388608:r.f&-8388609)&-67108865,Or(r)}Ht&&Vr(e.ac),e.ac=t.ac??null,t.ac=null}function Ef(e){for(var t=Ce;t!==null;t=t.next)if(t.records?.has(e))return!0;return!1}function Ga(e){var t=e.edges,r=e.deps;if(!(t===r||Ef(e))){for(var n of t)(r===null||!ir.call(r,n))&&wi(e,n);e.edges=r}}function $f(e,t){var r=e.reactions??(e.reactions=[]);ir.call(r,t)||r.push(t)}function wi(e,t){let r=t.reactions;if(r!==null){var n=Qs.call(r,e);if(n!==-1){var o=r.length-1;o===0?r=t.reactions=null:(r[n]=r[o],r.pop())}}if(r===null&&(t.f&2)!==0&&(ne===null||!ir.call(ne,t))){var i=t;if((i.f&512)!==0&&(i.f^=512,ot?.delete(i)),i.v!==J&&Or(i),Ht&&no(i)){po(),ie(i,2048),i.dv=null;for(var s=Ce;s!==null;s=s.next)s.records?.delete(i);ot?.delete(i)}Ra(i),oo(i)}}function oo(e){var t=e.edges;if(t!==null)for(var r=0;r<t.length;r++)wi(e,t[r])}function Zt(e){var t=e.f;if((t&16384)===0){ie(e,1024);var r=A;A=e;var n=V?ke(e.r):null;if(v){var o=It;jo(e.component_function);var i=Mt;yn(e.dev_stack??Mt)}try{if((t&16777232)!==0?uf(e):ro(e),Ts(e),(e.f&16384)!==0)return;var s=Ji(e);if(e.teardown=typeof s=="function"?s:null,(t&96)===0&&(e.wv=Rn),v&&Ot&&(e.f&2048)!==0&&e.edges!==null)for(var a of e.edges)a.set_during_effect&&(a.wv=vo(),a.set_during_effect=!1)}finally{A=r,V&&Ae(n),v&&(jo(o),yn(i))}}}function g(e){var t=e.f,r=(t&2)!==0,n=!1;vf?.add(e);var o=null;if(C!==null&&!ft){var i=A!==null&&(A.f&16384)!==0;if(!i&&(kt===null||!kt.has(e))){n=r&&(e.f&512)===0&&(C.f&512)!==0;var s=C.deps;if((C.f&2097152)!==0)e.rv<an&&(e.rv=an,ne===null&&s!==null&&s[st]===e?st++:ne===null?ne=[e]:ne.push(e));else{o=C;var a=C.edges;(a===null||!ir.call(a,e))&&(C.edges=a===null?[e]:[...a,e]),$f(e,C)}}}if(v){if(!ft&&Q===null&&dt&&!dt.warned&&(C===null||(C.f&2097152)===0)&&(dt.effect.f&2097152)===0&&!dt.effect_deps.has(e)){dt.warned=!0,ra(e.label);var f=Dt("traced at");f&&console.warn(f)}if(eo.delete(e),Ot&&!ft&&mo!==null&&C!==null&&mo.reaction===C){if(e.trace)e.trace();else if(f=Dt("traced at"),f){var _=mo.entries.get(e);_===void 0&&(_={traces:[]},mo.entries.set(e,_));var c=_.traces[_.traces.length-1];f.stack!==c?.stack&&_.traces.push(f)}}}if(it&&!On){var u=Sf(e);if(u!==void 0){if(u.e)throw u.v;return u.v}}var p;if(r){var d=e,h=(d.f&32768)===0;if(n&&(d.f|=512),(t&512)===0&&!h&&er===0){er=1;try{I===null?Tn(d):p=Sn(d)}finally{ql()}}else I===null?Tn(d):p=Sn(d);if(p!==void 0&&(d.f&512)===0&&C!==null&&!ft&&(C.f&2097152)!==0){var w=(fn??(fn=new Map)).get(d);fn.set(d,w===void 0||w===p.wv?p.wv:-1)}n&&!h&&(Zi(d),Tf(d))}else I!==null&&(p=I.get(e));if(o!==null&&Kl(o,e,p===void 0?e.wv:p.wv),p!==void 0&&p!==e){if(p.e)throw p.v;return p.v}if((e.f&8388608)!==0)throw e.v;return e.v}function Kl(e,t,r){var n=ps(e),o=n.deps;n.dv!==null&&(o===null||!ir.call(o,t))&&(n.deps=o===null?[t]:[...o,t],n.dv.push(r))}function Tf(e){if(e.f|=512,e.edges!==null)for(let t of e.edges)$f(t,e),(t.f&2)!==0&&(t.f&512)===0&&(Zi(t),Tf(t))}function Sf(e){var t=e.wv>Mn?void 0:se?.reverted_values.get(e);if((e.f&2)===0)return t;var r=e,n=(se??fo()).derived_cache,o=n.get(r);if(o!==void 0)return o;var i=t??I?.get(r),s=i===void 0?(r.f&67108864)!==0:i.assigned,a=i===void 0&&!s?r.dv:null,f=r.deps??[],_=s||a!==null,c=a?.length??f.length;i??(i={v:r.v,wv:r.wv,e:(r.f&8388608)!==0,assigned:(r.f&67108864)!==0});for(var u=0;_&&u<c;u++){var p=kf(f[u]);_=a===null?p<=i.wv:p===a[u]}return _?o=i:($n(r),o=gf,i.wv<o.wv&&!i.e&&!o.e&&r.equals.call(i,o.v)&&(o.wv=i.wv)),n.set(r,o),o}function kf(e){return(Sf(e)??I?.get(e)??e).wv}function re(e){var t=ft;try{return ft=!0,e()}finally{ft=t}}var Zl=["allowfullscreen","async","autofocus","autoplay","checked","controls","default","disabled","formnovalidate","indeterminate","inert","ismap","loop","multiple","muted","nomodule","novalidate","open","playsinline","readonly","required","reversed","seamless","selected","webkitdirectory","defer","disablepictureinpicture","disableremoteplayback"];var xv=[...Zl,"formNoValidate","isMap","noModule","playsInline","readOnly","value","volume","defaultValue","defaultChecked","srcObject","noValidate","allowFullscreen","disablePictureInPicture","disableRemotePlayback"];var Jl=["touchstart","touchmove"];function Af(e){return Jl.includes(e)}var Ql=["$state","$state.raw","$derived","$derived.by"],yv=[...Ql,"$state.eager","$state.snapshot","$props","$props.id","$bindable","$effect","$effect.pre","$effect.tracking","$effect.root","$effect.pending","$inspect","$inspect().with","$inspect.trace","$host"];var xi=Symbol("events"),ks=Symbol("propagation stopped at"),tu=new Set,Rf=new Set;var yi=new Map;function Rs(e){var t=new Set,r=n=>{for(var o=0;o<n.length;o++){var i=n[o];if(!t.has(i)){t.add(i);var s=Af(i);for(let _ of[e,document]){var a=yi.get(_);a===void 0&&(a=new Map,yi.set(_,a));var f=a.get(i);f===void 0?(_.addEventListener(i,Cf,{passive:s}),a.set(i,1)):a.set(i,f+1)}}}};return r(pn(tu)),Rf.add(r),()=>{for(var n of t)for(let s of[e,document]){var o=yi.get(s),i=o.get(n);--i==0?(s.removeEventListener(n,Cf),o.delete(n),o.size===0&&yi.delete(s)):o.set(n,i)}Rf.delete(r)}}var As=null,Ns=!1;function Cf(e){var t=this,r=e.cancelBubble;if(!(r&&e[ks]===t)){r||delete e[ks];var n=t.ownerDocument,o=e.type,i=e.composedPath?.()||[],s=i[0]||e.target;As=e,Ns||(Ns=!0,setTimeout(()=>{Ns=!1,As=null}));var a=0,f=As===e&&e[xi];if(f){var _=i.indexOf(f);if(_!==-1&&(t===document||t===window)){e[xi]=t;return}var c=i.indexOf(t);if(c===-1)return;_<=c&&(a=_)}if(s=i[a]||e.target,s!==t){ve(e,"currentTarget",{configurable:!0,get(){return s||n}});var u=C,p=A;ye(null),Te(null);try{for(var d,h=[];s!==null&&s!==t;){try{var w=s[xi]?.[o];w!=null&&(!s.disabled||e.target===s)&&w.call(s,e)}catch(m){d?h.push(m):d=m}if(e.cancelBubble){r||(e[ks]=t);break}a++,s=a<i.length?i[a]:null}if(d){for(let m of h)queueMicrotask(()=>{throw m});throw d}}finally{s=null,e[xi]=t,delete e.currentTarget,ye(u),Te(p)}}}}var Xv=globalThis?.window?.trustedTypes&&globalThis.window.trustedTypes.createPolicy("svelte-trusted-html",{createHTML:e=>e});var fu=Vi?"template":"TEMPLATE";function ht(e,t){var r=A;r.nodes===null&&(r.nodes={start:e,end:t,a:null,t:null})}function Of(e,t){var r=At();for(var n of e){if(typeof n=="string"){te(r,xs(n));continue}if(n===void 0||n[0][0]==="/"){te(r,yo(n?n[0].slice(3):""));continue}let[a,f,..._]=n,c=a==="svg"?hn:a==="math"?Ho:t;var o=Qt(a,c,f?.is);for(var i in f)nn(o,i,f[i]);if(_.length>0){var s=hi(o)===fu?o.content:o;te(s,Of(_,hi(o)==="foreignObject"?void 0:c))}te(r,o)}return r}function de(e,t){var r=(t&1)!==0;let n=(t&4)!==0?hn:(t&8)!==0?Ho:void 0;var o;function i(){var s=Of(e,n);return r?s:Oe(s)}return()=>{if(N)return ht(O,null),O;var s;if(y!==null?s=i():(o??(o=i()),s=nf(o,!0)),r){var a=Oe(s),f=on(s);ht(a,f)}else ht(s,s);return s}}function bi(e=""){if(!N){var t=xs(e+"");return ht(t,t),t}var r=O;return me(r)!==Ar?(Pe(r,r=In()),W(r)):bo(r),ht(r,r),r}function wr(){if(N)return ht(O,null),O;var e=At(),t=yo(""),r=We();return te(e,t),te(e,r),ht(t,r),e}function G(e,t){if(N){var r=A;((r.f&32768)===0||r.nodes.end===null)&&(r.nodes.end=O),Ve();return}e!==null&&Pe(e,t)}var uu=589824,Df=!1;var Nt,$o,Vt,ln,Se,bt,Et,$t,Ur,Bn,Hn,K,Mf,If,Cs,qr,Lf,Os,Ei,Ds,$i=class{constructor(t,r,n,o){F(this,K);L(this,"parent");L(this,"is_pending",!1);L(this,"transform_error");F(this,Nt);F(this,$o,N?O:null);F(this,Vt);F(this,ln);F(this,Se);F(this,bt,null);F(this,Et,null);F(this,$t,null);F(this,Ur,null);L(this,"local_pending_count",0);F(this,Bn,!1);F(this,Hn,[]);L(this,"effect_pending",null);L(this,"effect_pending_subscriber",null);P(this,Nt,t),P(this,Vt,r),P(this,ln,i=>{var s=A;s.b=this,s.f|=128,n(i)}),this.parent=A.b,this.transform_error=o??this.parent?.transform_error??(i=>i),P(this,Se,tt(()=>{if(N){let i=Wr(l(this,$o));Ve();let s=D&&i==="[!";if(i.startsWith("[?")){let f=JSON.parse(i.slice("[?".length));T(this,K,If).call(this,f)}else s?T(this,K,Lf).call(this):T(this,K,Mf).call(this)}else T(this,K,Os).call(this);if(D&&r.pending)return()=>{Lr.delete(this)}},uu)),N&&P(this,Nt,O)}defer_effect(t){l(this,Hn).push(t)}is_ready(t){return t.is_boundary_ready(l(this,bt))}reveal(){if(this.is_pending=!1,D&&Lr.delete(this),l(this,Et)&&gr(l(this,Et),()=>{P(this,Et,null)}),l(this,Ur)){var t=V?ke(l(this,Se).r):null;try{Pe(l(this,Nt),l(this,Ur)),P(this,Ur,null)}finally{V&&Ae(t)}}}queue_effects(t){for(let r of l(this,Hn))ie(r,2048),t.push(r);l(this,Hn).length=0}update_effect_pending(t){D&&(this.local_pending_count+=t,!(!this.effect_pending||l(this,Bn))&&(P(this,Bn,!0),Me(()=>{P(this,Bn,!1),this.effect_pending&&Br(this.effect_pending,this.local_pending_count)})))}error(t){if(t===gt||!Df||!l(this,Vt).onerror&&!l(this,Vt).failed)throw t;D&&R?.is_fork?(l(this,bt)&&R.skip_effect(l(this,bt)),l(this,Et)&&R.skip_effect(l(this,Et)),l(this,$t)&&R.skip_effect(l(this,$t)),R.oncommit(()=>{T(this,K,qr).call(this)||T(this,K,Ds).call(this,t)})):T(this,K,Ds).call(this,t)}};Nt=new WeakMap,$o=new WeakMap,Vt=new WeakMap,ln=new WeakMap,Se=new WeakMap,bt=new WeakMap,Et=new WeakMap,$t=new WeakMap,Ur=new WeakMap,Bn=new WeakMap,Hn=new WeakMap,K=new WeakSet,Mf=function(){var t=N;try{P(this,bt,ue(()=>l(this,ln).call(this,l(this,Nt))))}catch(r){t&&oe(!0),this.error(r)}},If=function(t){let r=l(this,Vt).failed,{reset:n,invoke_onerror:o}=T(this,K,Cs).call(this,t);Me(o),r&&P(this,$t,ue(()=>{r(l(this,Nt),()=>t,()=>n)}))},Cs=function(t){var r=!1,n=!1;let o=()=>{if(!T(this,K,qr).call(this)){if(r){aa();return}r=!0,n&&xa(),l(this,$t)!==null&&gr(l(this,$t),()=>{P(this,$t,null)}),T(this,K,Ei).call(this,()=>{T(this,K,Os).call(this)})}};return{reset:o,invoke_onerror:()=>{if(!T(this,K,qr).call(this))try{n=!0,l(this,Vt).onerror?.(t,o),n=!1}catch(s){Qe(s,l(this,Se)&&l(this,Se).parent)}}}},qr=function(){return(l(this,Se).f&33570816)!==0},Lf=function(){let t=l(this,Vt).pending;!D||!t||(this.is_pending=!0,P(this,Et,ue(()=>t(l(this,Nt)))),Me(()=>{if(!T(this,K,qr).call(this)){var r=V?ke(l(this,Se).r):null,n=P(this,Ur,At()),o=We();te(n,o);try{P(this,bt,T(this,K,Ei).call(this,()=>ue(()=>l(this,ln).call(this,o))));var i=je.ensure();!D||this.is_ready(i)?this.reveal():Lr.add(this)}catch(s){try{this.error(s)}catch(a){Qe(a,l(this,Se).parent)}}finally{V&&Ae(r)}}}))},Os=function(){try{this.local_pending_count=0,P(this,bt,ue(()=>{l(this,ln).call(this,l(this,Nt))}));let n=D?l(this,Vt).pending:void 0;var t=je.ensure();if(n&&!this.is_ready(t)){this.is_pending=!0;var r=P(this,Ur,At());Pn(l(this,bt),r),P(this,Et,ue(()=>n(l(this,Nt)))),Lr.add(this)}}catch(n){this.error(n)}},Ei=function(t){var r=A,n=C,o=q;Te(l(this,Se)),ye(l(this,Se)),ar(l(this,Se).ctx);var i=V?ke(l(this,Se).r):null;try{return je.ensure(),t()}finally{Te(r),ye(n),ar(o),V&&Ae(i)}},Ds=function(t){if(!Df)return;D&&this.is_pending&&(this.is_pending=!1,Lr.delete(this)),l(this,bt)&&(_e(l(this,bt)),P(this,bt,null)),l(this,Et)&&(_e(l(this,Et)),P(this,Et,null)),l(this,$t)&&(_e(l(this,$t)),P(this,$t,null)),N&&(W(l(this,$o)),xn(),W(jt()));let r=l(this,Vt).failed,n=o=>{if(T(this,K,qr).call(this))return;let{reset:i,invoke_onerror:s}=T(this,K,Cs).call(this,o);s(),r&&!T(this,K,qr).call(this)&&P(this,$t,T(this,K,Ei).call(this,()=>{try{return ue(()=>{var a=A;a.b=this,a.f|=128,r(l(this,Nt),()=>o,()=>i)})}catch(a){return Qe(a,l(this,Se).parent),null}}))};Me(()=>{if(!T(this,K,qr).call(this)){var o;try{o=this.transform_error(t)}catch(i){Qe(i,l(this,Se)&&l(this,Se).parent);return}o!==null&&typeof o=="object"&&typeof o.then=="function"?o.then(n,i=>Qe(i,l(this,Se)&&l(this,Se).parent)):n(o)}})};var Ms=!0;function Z(e,t){var n;var r=t==null?"":typeof t=="object"?"".concat(t):t;r!==(e[n=Wn]??(e[n]=Je(e)))&&(e[Wn]=r,rf(e,"".concat(r)))}function xr(e,t){return Pf(e,t)}function Ls(e,t){t.intro=t.intro??!1;let r=t.target,n=N,o=O;try{for(var i=Oe(r);i&&(me(i)!==Ze||Je(i)!=="[");)i=ge(i);if(!i)throw gt;oe(!0),W(i);let s=Pf(e,{...t,anchor:i});return D&&R!==null&&R.commit_writes(),oe(!1),s}catch(s){if(s instanceof Error&&s.message.split("\n").some(a=>a.startsWith("https://svelte.dev/e/")))throw s;return s!==gt&&console.warn("Failed to hydrate: ",s),t.recover===!1&&pa(),wo(r),oe(!1),xr(e,t)}finally{oe(n),W(o)}}function Pf(e,t){if(V&&t.renderer){var r=ke(t.renderer);try{return Ff(e,t)}finally{Ae(r)}}return Ff(e,t)}function Ff(e,{target:t,anchor:r,props:n={},events:o,context:i,intro:s=!0,transformError:a,renderer:f}){var _=void 0,c=lf(()=>{var u=r??te(t,We());new $i(u,{pending:()=>{}},d=>{wt({});var h=q;if(i&&(h.c=i),o&&(n.$$events=o),N&&ht(d,null),Ms=s,_=e(d,n)||Wo(),Ms=!0,N&&(A.nodes.end=O,O===null||me(O)!==Ze||Je(O)!=="]"))throw jr(),gt;xt()},a);var p=f?null:Rs(t);return()=>{if(p?.(),u!==r){var d=Ln(u);d&&ys(d,u)}}});return Is.set(_,c),_}var Is=new WeakMap;function Fs(e,t){let r=Is.get(e);return r?(Is.delete(e),r(t)):(v&&sa(),Promise.resolve())}var tr,qt,Ut,un,To,So,ko,Ao,yr=class{constructor(t,r=!0){L(this,"anchor");F(this,tr,new Map);F(this,qt,new Map);F(this,Ut,new Map);F(this,un,new Set);F(this,To,!0);F(this,So,null);F(this,ko,t=>{if(l(this,tr).has(t)){var r=V?ke(l(this,So)):null;try{var n=l(this,tr).get(t),o=l(this,qt).get(n);if(o)Fn(o),l(this,un).delete(n);else{var i=l(this,Ut).get(n);i&&(Fn(i.effect),l(this,qt).set(n,i.effect),l(this,Ut).delete(n),v&&(on(i.fragment)[Hi]=this.anchor),sr(on(i.fragment)),Pe(this.anchor,i.fragment),o=i.effect,o.f&=-33554433)}l(this,Ao).call(this,t);for(let[s,a]of l(this,qt)){if(s===n||l(this,un).has(s))continue;let f=()=>{if(Array.from(l(this,tr).values()).includes(s)){var c=At();Pn(a,c),te(c,We()),l(this,Ut).set(s,{effect:a,fragment:c})}else _e(a);l(this,un).delete(s),l(this,qt).delete(s)};l(this,To)||!o?(l(this,un).add(s),gr(a,f,!1)):f()}}finally{V&&Ae(r)}}});F(this,Ao,t=>{for(let n of l(this,tr).keys())(n===t||!n.linked)&&l(this,tr).delete(n);let r=Array.from(l(this,tr).values());for(let[n,o]of l(this,Ut))r.includes(n)||(_e(o.effect),l(this,Ut).delete(n))});this.anchor=t,P(this,To,r),P(this,So,y)}ensure(t,r){var n=R,o=xo();if(r&&!l(this,qt).has(t)&&!l(this,Ut).has(t))if(o){var i=At(),s=We();te(i,s);var a=ue(()=>r(s));a.f|=33554432,n.unskip_new_effect(a),l(this,Ut).set(t,{effect:a,fragment:i})}else l(this,qt).set(t,ue(()=>r(this.anchor)));if(l(this,tr).set(n,t),o){for(let[_,c]of l(this,qt))_===t?n.unskip_effect(c):n.skip_effect(c);for(let[_,c]of l(this,Ut))_===t?n.unskip_effect(c.effect):n.skip_effect(c.effect);n.oncommit(l(this,ko)),n.ondiscard(l(this,Ao))}else if(N&&(this.anchor=O),l(this,ko).call(this,n),!D&&n!==null&&n.has_skipped_branches){var f=l(this,qt).get(t);f!==void 0&&n.unskip_effect(f)}}};tr=new WeakMap,qt=new WeakMap,Ut=new WeakMap,un=new WeakMap,To=new WeakMap,So=new WeakMap,ko=new WeakMap,Ao=new WeakMap;function zr(e,t,r=!1){var n;N&&(n=O,Ve());var o=new yr(e),i=r?65536:0;function s(a,f){if(N){var _=Wr(n);if(a!==parseInt(_.substring(1))){var c=jt();W(c),o.anchor=c,oe(!1),o.ensure(a,f),oe(!0);return}}o.ensure(a,f)}tt(()=>{var a=!1;t((f,_=0)=>{a=!0,s(_,f)}),a||s(-1,null)},i)}function Yf(e){var t,r,n="";if(typeof e=="string"||typeof e=="number")n+=e;else if(typeof e=="object")if(Array.isArray(e)){var o=e.length;for(t=0;t<o;t++)e[t]&&(r=Yf(e[t]))&&(n&&(n+=" "),n+=r)}else for(r in e)e[r]&&(n&&(n+=" "),n+=r);return n}function Bf(){for(var e,t,r=0,n="",o=arguments.length;r<o;r++)(e=arguments[r])&&(t=Yf(e))&&(n&&(n+=" "),n+=t);return n}function Ti(e){return typeof e=="object"?Bf(e):e??""}var Hf=[..." 	\n\r\f\xA0\v\uFEFF"];function Vf(e,t,r){var n=e==null?"":""+e;if(t&&(n=n?n+" "+t:t),r){for(var o of Object.keys(r))if(r[o])n=n?n+" "+o:o;else if(n.length)for(var i=o.length,s=0;(s=n.indexOf(o,s))>=0;){var a=s+i;(s===0||Hf.includes(n[s-1]))&&(a===n.length||Hf.includes(n[a]))?n=(s===0?"":n.substring(0,s))+n.substring(a+1):s=a}}return n===""?null:n}function br(e,t){return t}function bu(e,t,r){for(var n=[],o=t.length,i,s=0;s<o;s++){let c=t[s];gr(c,()=>{if(i){if(i.pending.delete(c),i.done.add(c),i.pending.size===0){var u=e.outrogroups;Ps(e,pn(i.done)),u.delete(i),u.size===0&&(e.outrogroups=null)}}else n.push(c)},!1)}if(n.length===o){var a=r!==null&&e.pending.size===0;if(a){var f=r,_=Ln(f);wo(_),te(_,f),e.items.clear()}Ps(e,t,!a)}else{i={pending:new Set(t),done:new Set(n)};for(let c of n)i.pending.delete(c);(e.outrogroups??(e.outrogroups=new Set)).add(i)}}function jf(e){var t=new Set;for(let r of e.pending.values())for(let n of r)t.add(e.items.get(n).e);return t}function Ps(e,t,r=!0){for(var n=e.pending.size>0?jf(e):void 0,o=0;o<t.length;o++){var i=t[o];if(n?.has(i)){i.f|=33554432;let s=At();Pn(i,s),i!==e.effect.last&&(zt(e,i.prev,i.next),zt(e,e.effect.last,i),zt(e,i,null))}else _e(t[o],r)}}function Eu(e,t){if(e.outrogroups!==null){for(let r of e.outrogroups)if(r.pending.has(t)||r.done.has(t))return!0}return!1}var qf=new WeakMap,Uf={};function zf(){var e=qf.get(y??Uf);if(e)return e;var t=We();if(y){var r=At();te(r,t)}return qf.set(y??Uf,t),t}function Gt(e,t,r,n,o,i=null){var s=e,a=new Map,f=(t&4)!==0,_=y;if(f){var c=e;s=N?W(Oe(c)):te(c,We())}N&&Ve();var u=null,p=Zr(()=>{var x=r();return or(x)?x:x==null?[]:pn(x)});v&&St(p,"{#each ...}");var d=new Map,h=!0;function w(x){if((k.effect.f&16384)===0){var $=V?ke(_):null;try{k.pending.delete(x);var Y=g(p);k.fallback=u,$u(k,Y,s,t,n),u!==null&&(Y.length===0?(u.f&33554432)===0?Fn(u):(u.f^=33554432,Ro(u,null,s)):gr(u,()=>{u=null}))}finally{V&&Ae($)}E()}}function m(x){k.pending.delete(x),(k.effect.f&16384)===0&&E()}function E(){for(var x,$=k.effect.last;$!==null;){var Y=$.prev;if(($.f&32)!==0&&$!==u){if(($.f&33554432)===0)break;x??(x=jf(k)),!x.has($)&&!Eu(k,$)&&_e($)}$=Y}}var b=tt(()=>{var x=g(p),$=x.length;let Y=!1;if(N){var be=Wr(s)==="[!";be!==($===0)&&(s=jt(),W(s),oe(!1),Y=!0)}for(var B=new Set,U=R,Ye=xo(),fe=0;fe<$;fe+=1){N&&me(O)===Ze&&Je(O)==="]"&&(s=O,Y=!0,oe(!1));var ut=x[fe],ct=n(ut,fe);if(v){var Sr=n(ut,fe);ct!==Sr&&_a(String(fe),String(ct),String(Sr))}var De=h?null:a.get(ct);De?(De.v&&Br(De.v,ut),De.i&&Br(De.i,fe),Ye&&U.unskip_effect(De.e)):(De=Tu(a,h?s:zf(),ut,ct,fe,o,t,r),h||(De.e.f|=33554432,Ye&&U.unskip_new_effect(De.e)),a.set(ct,De)),B.add(ct)}if($===0&&i&&!u&&(h?u=ue(()=>i(s)):(u=ue(()=>i(zf())),u.f|=33554432,Ye&&U.unskip_new_effect(u))),Ye&&u!==null&&($===0?U.unskip_effect(u):U.skip_effect(u)),$>B.size&&(v?Su(x,n):qi("","","")),N&&$>0&&W(jt()),!h){if(d.set(U,B),Ye){for(let[Gr,nr]of a)B.has(Gr)||U.skip_effect(nr.e);U.oncommit(w),U.ondiscard(m)}else if(w(U),!D&&U!==null&&U.has_skipped_branches){for(let Gr of B){var kr=a.get(Gr);kr!==void 0&&U.unskip_effect(kr.e)}$===0&&u!==null&&U.unskip_effect(u)}}Y&&oe(!0),g(p)}),k={effect:b,flags:t,items:a,pending:d,outrogroups:null,fallback:u};h=!1,N&&(s=O)}function No(e){for(;e!==null&&(e.f&32)===0;)e=e.next;return e}function $u(e,t,r,n,o){var i=(n&8)!==0,s=t.length,a=e.items,f=No(e.effect.first),_,c=null,u,p=[],d=[],h,w,m,E;if(i)for(E=0;E<s;E+=1)h=t[E],w=o(h,E),m=a.get(w).e,(m.f&33554432)===0&&(m.nodes?.a?.measure(),(u??(u=new Set)).add(m));for(E=0;E<s;E+=1){if(h=t[E],w=o(h,E),m=a.get(w).e,e.outrogroups!==null)for(let fe of e.outrogroups)fe.pending.delete(m),fe.done.delete(m);if((m.f&8192)!==0&&(Fn(m),i&&(m.nodes?.a?.unfix(),(u??(u=new Set)).delete(m))),(m.f&33554432)!==0)if(m.f^=33554432,m===f)Ro(m,null,r);else{var b=c?c.next:f;m===e.effect.last&&(e.effect.last=m.prev),m.prev&&(m.prev.next=m.next),m.next&&(m.next.prev=m.prev),zt(e,c,m),zt(e,m,b),Ro(m,b,r),c=m,p=[],d=[],f=No(c.next);continue}if(m!==f){if(_!==void 0&&_.has(m)){if(p.length<d.length){var k=d[0],x;c=k.prev;var $=p[0],Y=p[p.length-1];for(x=0;x<p.length;x+=1)Ro(p[x],k,r);for(x=0;x<d.length;x+=1)_.delete(d[x]);zt(e,$.prev,Y.next),zt(e,c,$),zt(e,Y,k),f=k,c=Y,E-=1,p=[],d=[]}else _.delete(m),Ro(m,f,r),zt(e,m.prev,m.next),zt(e,m,c===null?e.effect.first:c.next),zt(e,c,m),c=m;continue}for(p=[],d=[];f!==null&&f!==m;)(_??(_=new Set)).add(f),d.push(f),f=No(f.next);if(f===null)continue}(m.f&33554432)===0&&p.push(m),c=m,f=No(m.next)}if(e.outrogroups!==null){for(let fe of e.outrogroups)fe.pending.size===0&&(Ps(e,pn(fe.done)),e.outrogroups?.delete(fe));e.outrogroups.size===0&&(e.outrogroups=null)}if(f!==null||_!==void 0){var be=[];if(_!==void 0)for(m of _)(m.f&8192)===0&&be.push(m);for(;f!==null;)(f.f&8192)===0&&f!==e.fallback&&be.push(f),f=No(f.next);var B=be.length;if(B>0){var U=(n&4)!==0&&s===0?r:null;if(i){for(E=0;E<B;E+=1){var Ye=be[E].nodes?.a;Ye?.measure(),Ye?.capture_size()}for(E=0;E<B;E+=1)be[E].nodes?.a?.set_position();for(E=0;E<B;E+=1)be[E].nodes?.a?.set_transform()}bu(e,be,U)}}i&&Me(()=>{if(u!==void 0)for(m of u)m.nodes?.a?.apply()})}function Tu(e,t,r,n,o,i,s,a){var f=(s&1)!==0?(s&16)===0?Yr(r,!1,!1):vt(r):null,_=(s&2)!==0?vt(o):null;return v&&f&&(f.trace=()=>{a()[_?.v??o]}),{v:f,i:_,e:ue(()=>(i(t,f??r,_??o,a),()=>{e.delete(n)}))}}function Ro(e,t,r){if(e.nodes)for(var n=e.nodes.start,o=e.nodes.end,i=t&&(t.f&33554432)===0?t.nodes.start:r;n!==null;){var s=ge(n);if(Pe(i,n),n===o)return;n=s}}function zt(e,t,r){t===null?e.effect.first=r:t.next=r,r===null?e.effect.last=t:r.prev=t}function Su(e,t){let r=new Map,n=e.length;for(let o=0;o<n;o++){let i=t(e[o],o);if(r.has(i)){let s=String(r.get(i)),a=String(o),f=String(i);f.startsWith("[object ")&&(f=null),qi(s,a,f)}r.set(i,o)}}function Rt(e,t,r,n,o,i){var s=e[jn];if(N||s!==r||s===void 0||V&&y!==null){var a=Vf(r,n,i);(!N||a!==Eo(e,"class"))&&(a==null?sn(e,"class"):t?e.className=a:nn(e,"class",a)),e[jn]=r}else if(i&&o!==i)for(var f in i){var _=!!i[f];(o==null||_!==!!o[f])&&of(e,f,_)}return i}function ki(e,t,r){if(e==null)return t(void 0),r&&r(void 0),He;let n=re(()=>e.subscribe(t,r));return n.unsubscribe?()=>n.unsubscribe():n}var Vn=[];function Ai(e,t=He){let r=null,n=new Set;function o(a){if(zo(e,a)&&(e=a,r)){let f=!Vn.length;for(let _ of n)_[1](),Vn.push(_,e);if(f){for(let _=0;_<Vn.length;_+=2)Vn[_][0](Vn[_+1]);Vn.length=0}}}function i(a){o(a(e))}function s(a,f=He){let _=[a,f];return n.add(_),n.size===1&&(r=t(o,i)||He),a(e),()=>{n.delete(_),n.size===0&&r&&(r(),r=null)}}return{set:o,update:i,subscribe:s}}function Ni(e){let t;return ki(e,r=>t=r)(),t}var Ri=!1,Hs=Symbol("unmounted");function Er(e,t,r){let n=r[t]??(r[t]={store:null,source:Yr(void 0),unsubscribe:He});if(v&&(n.source.label=t),n.store!==e&&!(Hs in r))if(n.unsubscribe(),n.store=e??null,e==null)n.source.v=void 0,n.unsubscribe=He;else{var o=!0;n.unsubscribe=ki(e,i=>{o?n.source.v=i:pr(n.source,i)}),o=!1}return e&&Hs in r?Ni(e):g(n.source)}function $r(){let e={};function t(){Re(()=>{for(var r in e)e[r].unsubscribe();ve(e,Hs,{enumerable:!1,value:!0})})}return[e,t]}function Vs(e){var t=Ri;try{return Ri=!1,[e(),Ri]}finally{Ri=t}}function qs(e,t,r,n){var o=!Cr||(r&2)!==0,i=(r&8)!==0,s=(r&16)!==0,a=n,f=!0,_=void 0,c=()=>s&&o?(_??(_=Dr(n)),g(_)):(f&&(f=!1,a=s?re(n):n),a);let u;if(i){var p=_t in e||Gn in e;u=Be(e,t)?.set??(p&&t in e?k=>e[t]=k:void 0)}var d,h=!1;i?[d,h]=Vs(()=>e[t]):d=e[t],d===void 0&&n!==void 0&&(d=c(),u&&(o&&va(t),u(d)));var w;if(o?w=()=>{var k=e[t];return k===void 0?c():(f=!0,k)}:w=()=>{var k=e[t];return k!==void 0&&(a=void 0),k===void 0?a:k},o&&(r&4)===0)return w;if(u){var m=e.$$legacy;return(function(k,x){return arguments.length>0?((!o||!x||m||h)&&u(x?w():k),k):w()})}var E=((r&1)!==0?Dr:Zr)(w);v&&(E.label=t),i&&g(E);var b=A;return(function(k,x){if(arguments.length>0){let $=x?g(E):o&&i?Jt(k):k;return pr(E,$),a!==void 0&&(a=$),k}return(b.f&16384)!==0?E.v:g(E)})}function Jf(e){return new Us(e)}var Tr,Ct,Us=class{constructor(t){F(this,Tr);F(this,Ct);var r=new Map,n=(s,a)=>{var f=Yr(a,!1,!1);return r.set(s,f),f};let o=new Proxy({...t.props||{},$$events:{}},{get(s,a){return g(r.get(a)??n(a,Reflect.get(s,a)))},has(s,a){return a===Gn?!0:(g(r.get(a)??n(a,Reflect.get(s,a))),Reflect.has(s,a))},set(s,a,f){return pr(r.get(a)??n(a,f),f),Reflect.set(s,a,f)}}),i={target:t.target,anchor:t.anchor,props:o,context:t.context,intro:t.intro??!1,recover:t.recover,transformError:t.transformError};P(this,Ct,t.hydrate?Ls(t.component,i):xr(t.component,i)),!D&&(!t?.props?.$$host||t.sync===!1)&&Cn(),P(this,Tr,o.$$events);for(let s of Object.keys(l(this,Ct)))s==="$set"||s==="$destroy"||s==="$on"||ve(this,s,{get(){return l(this,Ct)[s]},set(a){l(this,Ct)[s]=a},enumerable:!0});l(this,Ct).$set=s=>{Object.assign(o,s)},l(this,Ct).$destroy=()=>{Fs(l(this,Ct))}}$set(t){l(this,Ct).$set(t)}$on(t,r){l(this,Tr)[t]=l(this,Tr)[t]||[];let n=(...o)=>r.call(this,...o);return l(this,Tr)[t].push(n),()=>{l(this,Tr)[t]=l(this,Tr)[t].filter(o=>o!==n)}}$destroy(){l(this,Ct).$destroy()}};Tr=new WeakMap,Ct=new WeakMap;var oc;typeof HTMLElement=="function"&&(oc=class extends HTMLElement{constructor(t,r,n){super();L(this,"$$ctor");L(this,"$$s");L(this,"$$c");L(this,"$$cn",!1);L(this,"$$d",{});L(this,"$$r",!1);L(this,"$$p_d",{});L(this,"$$l",{});L(this,"$$l_u",new Map);L(this,"$$me");L(this,"$$shadowRoot",null);this.$$ctor=t,this.$$s=r,n&&(this.$$shadowRoot=this.attachShadow(n))}addEventListener(t,r,n){if(this.$$l[t]=this.$$l[t]||[],this.$$l[t].push(r),this.$$c){let o=this.$$c.$on(t,r);this.$$l_u.set(r,o)}super.addEventListener(t,r,n)}removeEventListener(t,r,n){if(super.removeEventListener(t,r,n),this.$$c){let o=this.$$l_u.get(r);o&&(o(),this.$$l_u.delete(r))}}async connectedCallback(){if(this.$$cn=!0,!this.$$c){let t=function(o){return i=>{let s=Qt("slot");o!=="default"&&(s.name=o),G(i,s)}};if(await Promise.resolve(),!this.$$cn||this.$$c)return;let r={},n=ic(this);for(let o of this.$$s)o in n&&(o==="default"&&!this.$$d.children?(this.$$d.children=t(o),r.default=!0):r[o]=t(o));for(let o of this.attributes){let i=this.$$g_p(o.name);i in this.$$d||(this.$$d[i]=zs(i,o.value,this.$$p_d,"toProp"))}for(let o in this.$$p_d)!(o in this.$$d)&&this[o]!==void 0&&(this.$$d[o]=this[o],delete this[o]);this.$$c=Jf({component:this.$$ctor,target:this.$$shadowRoot||this,props:{...this.$$d,$$slots:r,$$host:this}}),this.$$me=gi(()=>{lt(()=>{this.$$r=!0;for(let o of Ii(this.$$c)){if(!this.$$p_d[o]?.reflect)continue;this.$$d[o]=this.$$c[o];let i=zs(o,this.$$d[o],this.$$p_d,"toAttribute");i==null?this.removeAttribute(this.$$p_d[o].attribute||o):this.setAttribute(this.$$p_d[o].attribute||o,i)}this.$$r=!1})});for(let o in this.$$l)for(let i of this.$$l[o]){let s=this.$$c.$on(o,i);this.$$l_u.set(i,s)}this.$$l={}}}attributeChangedCallback(t,r,n){this.$$r||(t=this.$$g_p(t),this.$$d[t]=zs(t,n,this.$$p_d,"toProp"),this.$$c?.$set({[t]:this.$$d[t]}))}disconnectedCallback(){this.$$cn=!1,Promise.resolve().then(()=>{!this.$$cn&&this.$$c&&(this.$$c.$destroy(),this.$$me(),this.$$c=void 0)})}$$g_p(t){return Ii(this.$$p_d).find(r=>this.$$p_d[r].attribute===t||!this.$$p_d[r].attribute&&r.toLowerCase()===t)||t}});function zs(e,t,r,n){let o=r[e]?.type;if(t=o==="Boolean"&&typeof t!="boolean"?t!=null:t,!n||!r[e])return t;if(n==="toAttribute")switch(o){case"Object":case"Array":return t==null?null:JSON.stringify(t);case"Boolean":return t?"":null;case"Number":return t??null;default:return t}else switch(o){case"Object":case"Array":return t&&JSON.parse(t);case"Boolean":return t;case"Number":return t!=null?+t:t;default:return t}}function ic(e){let t={};return e.childNodes.forEach(r=>{t[r.slot||"default"]=!0}),t}if(v){let e=function(t){if(!(t in globalThis)){let r;Object.defineProperty(globalThis,t,{configurable:!0,get:()=>{if(r!==void 0)return r;ma(t)},set:n=>{r=n}})}};e("$state"),e("$effect"),e("$derived"),e("$inspect"),e("$props"),e("$bindable")}tf();var Qf;typeof window<"u"&&((Qf=globalThis.__svelte??(globalThis.__svelte={})).v??(Qf.v=new Set)).add("5");var pe=e=>typeof e=="number"&&Number.isFinite(e),Xe=e=>pe(e)?new Date(e*1e3).toLocaleString("zh-CN",{hour12:!1,timeZoneName:"short"}):"\u672A\u77E5",Oo=e=>pe(e)&&e>=0?(e*1e3).toFixed(1)+" ms":"",Ci=e=>e==="system"?"\u7CFB\u7EDF\u9ED8\u8BA4\u8DEF\u5F84":e==="proxy"?"\u663E\u5F0F\u4EE3\u7406\u8DEF\u5F84":e==="local"?"\u672C\u5730\u88AB\u52A8\u89C2\u6D4B":"\u672A\u77E5\u8DEF\u5F84";function cn(e){if(!pe(e)||e<0)return"\u672A\u77E5";let t=Math.floor(e);return t<60?t+" \u79D2":t<3600?Math.floor(t/60)+" \u5206 "+t%60+" \u79D2":Math.floor(t/3600)+" \u5C0F\u65F6 "+Math.floor(t%3600/60)+" \u5206"}var qn=e=>e==="success"?"ok":e==="failure"?"fail":"unknown";var ac=de([["circle",{cx:"7",cy:"7",r:"4.4"}],["path",{d:"M7 4.3V7.1L9.1 8.3"}]],5),fc=de([["path",{d:"M3.2 7.3 5.7 9.8 10.8 4.2"}]],4),lc=de([["path",{d:"M4 4 10 10M10 4 4 10"}]],4),uc=de([["path",{d:"M5.2 5.5a1.9 1.9 0 1 1 3.1 1.5c-.6.4-1.1.8-1.1 1.6"}],["circle",{cx:"7.2",cy:"10",r:".5"}]],5),cc=de([["span",null,["svg",{class:"status-icon",viewBox:"0 0 14 14",width:"14",height:"14","aria-hidden":"true",fill:"none",stroke:"currentColor","stroke-width":"1.6","stroke-linecap":"round","stroke-linejoin":"round"},,]," "]]);function Do(e,t){wt(t,!0);let r=qs(t,"stale",3,!1),n=new Map(Object.entries({success:"\u6210\u529F",failure:"\u5931\u8D25",observed:"\u5DF2\u89C2\u6D4B",unknown:"\u672A\u77E5",skipped:"\u5DF2\u8DF3\u8FC7"}));var o=cc(),i=ee(o),s=ee(i);{var a=p=>{var d=ac();xn(),G(p,d)},f=p=>{var d=fc();G(p,d)},_=p=>{var d=lc();G(p,d)},c=p=>{var d=uc();xn(),G(p,d)};zr(s,p=>{r()?p(a):t.status==="success"?p(f,1):t.status==="failure"?p(_,2):p(c,-1)})}j(i);var u=z(i);j(o),Ke((p,d)=>{Rt(o,1,"badge ".concat(p??"")),Z(u,"".concat(r()&&t.status?"\u5F53\u524D\u672A\u77E5 \xB7 \u5386\u53F2":"").concat(d??""))},[()=>r()?"unknown":qn(t.status),()=>n.get(t.status??"")??"\u672A\u77E5"]),G(e,o),xt()}var _c=de([["li",null,["span",{class:"path-probe-id"}," "],["span",{class:"path-probe-ms"}," "]]]),dc=de([["ul",{class:"path-probes"}]]),pc=de([["article",null,["div",{class:"path-head"},["h2",null," "],,]," ",["p",{class:"muted"},,]," ",["p",{class:"muted"}," "]," ",,]]);function Gs(e,t){wt(t,!0);let r=()=>Er(t.view,"$view",n),[n,o]=$r();var i=wr(),s=mr(i);Gt(s,16,()=>["system","proxy"],br,(a,f)=>{let _=pt(()=>r().samples.filter(B=>B.path===f)),c=pt(()=>!r().fresh||!g(_).length||!g(_).every(r().recent)?void 0:g(_).some(B=>B.status==="failure")?"failure":g(_).every(B=>B.status==="success")?"success":void 0);var u=pc(),p=ee(u),d=ee(p),h=ae(d,!0),w=z(d);{let B=pt(()=>!r().fresh&&g(_).length>0);Do(w,{get status(){return g(c)},get stale(){return g(B)}})}j(p);var m=z(p,2),E=ee(m);{var b=B=>{var U=bi();Ke(()=>Z(U,"".concat(g(_).length??""," \u9879\u6700\u8FD1\u63A2\u6D4B \xB7 ").concat(g(c)==="failure"?"\u5B58\u5728\u5931\u8D25\u63A2\u6D4B\uFF0C\u8BF7\u68C0\u67E5\u8BC1\u636E":g(c)==="success"?"\u6240\u5217\u6700\u8FD1\u63A2\u6D4B\u6210\u529F":"\u5F53\u524D\u7ED3\u679C\u4E0D\u8DB3\u4EE5\u5224\u65AD"))),G(B,U)},k=B=>{var U=bi("\u6682\u65E0\u5BF9\u5E94\u8DEF\u5F84\u7684\u63A2\u6D4B\u6570\u636E");G(B,U)};zr(E,B=>{g(_).length?B(b):B(k,-1)})}j(m);var x=z(m,2),$=ae(x,!0),Y=z(x,2);{var be=B=>{var U=dc();Gt(U,21,()=>g(_),Ye=>Ye.id,(Ye,fe)=>{var ut=_c(),ct=ee(ut),Sr=ae(ct,!0),De=z(ct),kr=ae(De,!0);j(ut),Ke(Gr=>{Z(Sr,g(fe).id||"\u672A\u77E5\u63A2\u6D4B"),Z(kr,Gr)},[()=>Oo(g(fe).timings?.total)||"\u672A\u63D0\u4F9B"]),G(Ye,ut)}),j(U),G(B,U)};zr(Y,B=>{g(_).length&&B(be)})}j(u),Ke((B,U)=>{Rt(u,1,"card status-".concat(B??"")),Z(h,U),Z($,f==="system"?"\u53EF\u80FD\u7ECF\u8FC7 TUN \u6216\u51FA\u53E3\u8282\u70B9\uFF0C\u4E0D\u8868\u793A\u7ED5\u8FC7\u4EE3\u7406\u3002":"\u4EC5\u8868\u793A\u6307\u5B9A\u4EE3\u7406\u7AEF\u70B9\u8DEF\u5F84\uFF0C\u4E0D\u4EE3\u8868\u5168\u90E8\u7CFB\u7EDF\u6D41\u91CF\u3002")},[()=>qn(g(c)),()=>Ci(f)]),G(a,u)}),G(e,i),xt(),o()}var vc=de([["p",null," "]]),mc=de([["p",{class:"muted"},"\u5F53\u524D\u5FEB\u7167\u672A\u8BB0\u5F55\u7A7A\u7A97\uFF1B\u8FD9\u4E0D\u4FDD\u8BC1\u5386\u53F2\u76D1\u63A7\u8FDE\u7EED\u6216\u7F51\u7EDC\u6B63\u5E38\u3002"]]);function js(e,t){wt(t,!0);let r=()=>Er(t.view,"$view",n),[n,o]=$r();var i=wr(),s=mr(i);Gt(s,1,()=>r().gaps,br,(a,f)=>{let _=pt(()=>g(f).reason==="collector_restart"?"\u91C7\u96C6\u5668\u91CD\u542F":g(f).reason==="sleep_or_clock_jump"?"\u4F11\u7720\u6216\u65F6\u949F\u8DF3\u53D8":g(f).reason||"\u672A\u77E5\u539F\u56E0"),c=pt(()=>pe(g(f).end)&&pe(g(f).start)?g(f).end-g(f).start:null);var u=vc(),p=ae(u);Ke((d,h,w,m)=>{Rt(u,1,d),Z(p,"".concat(h??""," \u2192 ").concat(w??""," \xB7 ").concat(g(_)??""," \xB7 ").concat(m??""))},[()=>Ti(g(f).reason==="collector_restart"&&pe(g(c))&&g(c)>=180?"gap-long":"muted"),()=>Xe(g(f).start),()=>Xe(g(f).end),()=>cn(g(c))]),G(a,u)},a=>{var f=mc();G(a,f)}),G(e,i),xt(),o()}var hc=de([["div",null,["dt",null," "],["dd",null," "]]]),gc=de([["p",{class:"muted"}," "]]),wc=de([["article",null,["div",{class:"row-head"},["h2",null," "],,]," ",["dl",{class:"details"},["div",null,["dt",null,"\u8DEF\u5F84 / \u7C7B\u578B"],["dd",null," "]]," ",["div",null,["dt",null,"\u89C2\u6D4B\u65F6\u95F4"],["dd",null," "]]," ",["div",null,["dt",null,"\u603B\u8017\u65F6"],["dd",null," "]]]," ",["dl",{class:"details timings"}]," ",," ",["details",{class:"evidence-fold"},["summary",null,"\u8BC1\u636E"],["pre",{class:"evidence"}," "]]]]),xc=de([["div",{class:"empty"},"\u6682\u65E0\u63A2\u6D4B\u7ED3\u679C\u3002\u7F3A\u5C11\u6570\u636E\u4E0D\u4EE3\u8868\u6210\u529F\u3002"]]);function Ws(e,t){wt(t,!0);let r=()=>Er(t.view,"$view",n),[n,o]=$r(),i=[["dns","DNS"],["connect","\u8FDE\u63A5"],["tls","TLS"],["first_byte","\u9996\u5B57\u8282"],["total","\u603B\u8BA1"]];function s(c){let u=h=>h!=null&&h!==!1&&h!=="",p=Array.isArray(c.interfaces)?c.interfaces.length:0,d=Array.isArray(c.ipv4_default_routes)&&c.ipv4_default_routes.length>0;return"\u63A5\u53E3 ".concat(p," \u4E2A \xB7 ").concat(d?"\u6709 IPv4 \u9ED8\u8BA4\u8DEF\u7531":"\u65E0 IPv4 \u9ED8\u8BA4\u8DEF\u7531"," \xB7 ").concat(u(c.service_observation_error)?"\u670D\u52A1\u89C2\u6D4B\u6709\u8BEF":"\u670D\u52A1\u89C2\u6D4B\u65E0\u62A5\u9519"," \xB7 ").concat(u(c.route_observation_error)?"\u8DEF\u7531\u89C2\u6D4B\u6709\u8BEF":"\u8DEF\u7531\u89C2\u6D4B\u65E0\u62A5\u9519")}function a(c){return JSON.stringify({error:c.error??null,http_status:c.http_status??null,timings_seconds:c.timings||{},...c.type==="passive"?{synthetic:c.synthetic??!1,platform:c.platform,interfaces:c.interfaces,interface_states:c.interface_states,interface_observation_error:c.interface_observation_error,route_observation_error:c.route_observation_error,services:c.services,service_observation_error:c.service_observation_error,ipv4_default_routes:c.ipv4_default_routes,route_fingerprint:c.route_fingerprint,macos_readonly:c.macos_readonly??null}:{}},null,2)}var f=wr(),_=mr(f);Gt(_,1,()=>r().samples,c=>c.id,(c,u)=>{let p=pt(()=>!r().recent(g(u)));var d=wc(),h=ee(d),w=ee(h),m=ae(w,!0),E=z(w);Do(E,{get status(){return g(u).status},get stale(){return g(p)}}),j(h);var b=z(h,2),k=ee(b),x=z(ee(k)),$=ae(x);j(k);var Y=z(k,2),be=z(ee(Y)),B=ae(be,!0);j(Y);var U=z(Y,2),Ye=z(ee(U)),fe=ae(Ye,!0);j(U),j(b);var ut=z(b,2);Gt(ut,21,()=>i,br,(nr,_n)=>{var dn=pt(()=>Pi(g(_n),2));let zn=()=>g(dn)[0],Oi=()=>g(dn)[1];var Di=hc(),Zs=ee(Di),al=ae(Zs,!0),fl=z(Zs),ll=ae(fl,!0);j(Di),Ke(ul=>{Z(al,Oi()),Z(ll,ul)},[()=>Oo(g(u).timings?.[zn()])]),G(nr,Di)}),j(ut);var ct=z(ut,2);{var Sr=nr=>{var _n=gc(),dn=ae(_n,!0);Ke(zn=>Z(dn,zn),[()=>s(g(u))]),G(nr,_n)};zr(ct,nr=>{g(u).type==="passive"&&nr(Sr)})}var De=z(ct,2),kr=z(ee(De)),Gr=ae(kr,!0);j(De),j(d),Ke((nr,_n,dn,zn,Oi)=>{Rt(d,1,"card status-".concat(nr??"")),Z(m,g(u).id),Z($,"".concat(_n??""," / ").concat((g(u).type||"\u672A\u77E5")??"")),Z(B,dn),Z(fe,zn),Z(Gr,Oi)},[()=>g(p)?"unknown":qn(g(u).status),()=>Ci(g(u).path),()=>Xe(g(u).observed_at),()=>Oo(g(u).timings?.total)||"\u672A\u63D0\u4F9B",()=>a(g(u))]),G(c,d)},c=>{var u=xc();G(c,u)}),G(e,f),xt(),o()}var yc=de([["article",{class:"card"},["div",{class:"row-head"},["h2",null," "]," ",["span",null," "]]," ",["dl",{class:"details"},["div",null,["dt",null,"\u9996\u6B21\u5931\u8D25"],["dd",null," "]]," ",["div",null,["dt",null,"\u6062\u590D\u786E\u8BA4"],["dd",null," "]]," ",["div",null,["dt",null,"\u89C2\u6D4B\u533A\u95F4\u957F\u5EA6"],["dd",null," "]]]," ",["p",{class:"muted"},"\u65F6\u95F4\u662F\u63A2\u6D4B\u89C2\u5BDF\u8FB9\u754C\uFF0C\u5E76\u975E\u7CBE\u786E\u6545\u969C\u8D77\u6B62\uFF1B\u76D1\u63A7\u4E2D\u65AD\u4E0D\u89C6\u4E3A\u6062\u590D\u3002"]," ",["pre",{class:"evidence"}," "]]]),bc=de([["div",{class:"empty"},"\u5F53\u524D\u5FEB\u7167\u672A\u8BB0\u5F55\u4E8B\u4EF6\uFF1B\u4E0D\u7B49\u540C\u4E8E\u7F51\u7EDC\u4ECE\u672A\u53D1\u751F\u6545\u969C\u3002"]]);function Ks(e,t){wt(t,!0);let r=()=>Er(t.view,"$view",n),[n,o]=$r();var i=wr(),s=mr(i);Gt(s,1,()=>r().incidents,br,(a,f)=>{let _=pt(()=>pe(g(f).recovered_at)&&g(f).end_reason==="recovered"),c=pt(()=>g(_)?"\u5DF2\u89C2\u5BDF\u5230\u6062\u590D":g(f).end_reason==="observation_gap"?"\u76D1\u63A7\u4E2D\u65AD \xB7 \u7ED3\u675F\u672A\u77E5":r().fresh?"\u672A\u8BB0\u5F55\u6062\u590D":"\u5F53\u524D\u672A\u77E5 \xB7 \u672A\u8BB0\u5F55\u6062\u590D");var u=yc(),p=ee(u),d=ee(p),h=ae(d),w=z(d,2),m=ae(w,!0);j(p);var E=z(p,2),b=ee(E),k=z(ee(b)),x=ae(k,!0);j(b);var $=z(b,2),Y=z(ee($)),be=ae(Y,!0);j($);var B=z($,2),U=z(ee(B)),Ye=ae(U,!0);j(B),j(E);var fe=z(E,4),ut=ae(fe,!0);j(u),Ke((ct,Sr,De,kr)=>{Z(h,"#".concat(g(f).id??"?"??""," \xB7 ").concat((g(f).probe||"\u672A\u77E5\u63A2\u6D4B")??"")),Rt(w,1,"badge ".concat(g(_)?"ok":"unknown")),Z(m,g(c)),Z(x,ct),Z(be,Sr),Z(Ye,De),Z(ut,kr)},[()=>Xe(g(f).first_failure),()=>g(_)?Xe(g(f).recovered_at):"\u672A\u77E5",()=>pe(g(f).first_failure)&&g(_)?cn(g(f).recovered_at-g(f).first_failure):"\u672A\u786E\u5B9A",()=>JSON.stringify({confirmed_at:Xe(g(f).confirmed_at),last_success:Xe(g(f).last_success),recovery_first:Xe(g(f).recovery_first),end_reason:g(f).end_reason??null,evidence:"\u8FDE\u7EED\u5931\u8D25\u8FBE\u5230\u4E8B\u4EF6\u8BB0\u5F55\u9608\u503C\uFF1B\u6839\u56E0\u672A\u5224\u5B9A"},null,2)]),G(a,u)},a=>{var f=bc();G(a,f)}),G(e,i),xt(),o()}var Un=e=>!!e&&typeof e=="object"&&!Array.isArray(e),Xs=e=>Array.isArray(e)&&e.every(Un);async function el(e){if(!e.ok)return null;let t=await e.json();return!Un(t)||t.schema_version!==1||["native_desktop","local_egress_control","channel_management","config_management","network_mutations","daemon"].some(r=>r in t&&typeof t[r]!="boolean")?null:t}async function tl(e){if(!e.ok)throw new Error("snapshot_http_error");let t=await e.json();if(!Un(t)||t.schema_version!==1||!Un(t.collector)||!Xs(t.samples)||!Xs(t.incidents)||!Xs(t.gaps)||t.samples.some(r=>typeof r.id!="string"))throw new Error("invalid_snapshot");return{...t,schema_version:1,collector:t.collector,samples:t.samples,incidents:t.incidents,gaps:t.gaps}}async function rl(e,t,r,n){if(!n())throw new Error("read_only");let o=new AbortController,i=setTimeout(()=>o.abort(),r);try{let s=await fetch(e,{method:"POST",signal:o.signal,cache:"no-store",credentials:"same-origin",headers:{"Content-Type":"application/json",Accept:"application/json"},body:JSON.stringify(t)}),a=await s.json().catch(()=>null);if(!s.ok)throw new Error(Un(a)&&typeof a.error=="string"?a.error:"http_"+s.status);if(!Un(a))throw new Error("invalid_response");return a}finally{clearTimeout(i)}}var nl="nmd-theme";function ol(e){return e==="light"||e==="dark"?e:"system"}function il(){let e=document.querySelectorAll("[data-theme-choice]");function t(r){let n=document.documentElement;r==="system"?delete n.dataset.theme:n.dataset.theme=r,e.forEach(o=>o.setAttribute("aria-pressed",String(o.dataset.themeChoice===r)))}try{t(ol(localStorage.getItem(nl)))}catch{t("system")}e.forEach(r=>r.addEventListener("click",()=>{let n=ol(r.dataset.themeChoice);t(n);try{localStorage.setItem(nl,n)}catch{}}))}function Ec(e){let t=new Date(e*1e3),r=t.toLocaleTimeString("zh-CN",{hour12:!1,hour:"2-digit",minute:"2-digit"});return"".concat(t.getMonth()+1,"/").concat(t.getDate()," ").concat(r)}function sl(e,t,r){let n=$=>document.getElementById($),o=($,Y)=>{n($).textContent=Y},i=Date.now()/1e3,s=e?.collector,a=s?.data_origin==="demo",f=s?.last_sample_at,_=pe(f)?i-f:null,c=pe(s?.expected_cycle_seconds)?s.expected_cycle_seconds:pe(s?.interval_seconds)?s.interval_seconds:30,u=Math.max(30,c*2),p=!t&&s?.state==="fresh"&&_!==null&&_>=-2&&_<=u,d=$=>p&&pe($.observed_at)&&i-$.observed_at>=-2&&i-$.observed_at<=u,h=!t&&s&&s.state!=="no_data"&&_!==null&&_>u;if(n("connection").hidden=p,n("snapshot-freshness").hidden=!p,o("snapshot-freshness",p?"".concat(cn(Math.max(0,_)),"\u524D \xB7 \u6BCF 5 \u79D2\u5237\u65B0"):""),!p){let $=t?"".concat(t," \u5F53\u524D\u72B6\u6001\u672A\u77E5\uFF1B\u65E7\u8BB0\u5F55\u4EC5\u4F9B\u5386\u53F2\u53C2\u8003\u3002"):s&&s.state!=="no_data"?"\u76D1\u63A7\u6570\u636E\u5DF2\u8FC7\u671F\u6216\u65F6\u95F4\u65E0\u6548\uFF0C\u5F53\u524D\u7F51\u7EDC\u72B6\u6001\u672A\u77E5\u3002\u8D85\u8FC7 ".concat(u," \u79D2\u65E0\u65B0\u91C7\u6837\u5373\u89C6\u4E3A\u8FC7\u671F\u3002"):"\u5C1A\u65E0\u76D1\u63A7\u6570\u636E\u3002\u7F51\u7EDC\u72B6\u6001\u672A\u77E5\uFF0C\u8BF7\u901A\u8FC7 nmd CLI \u914D\u7F6E\u5E76\u542F\u52A8\u91C7\u96C6\u5668\u3002";o("connection",$)}o("collector-state",a?"\u6A21\u62DF\u6837\u672C":p?"\u6700\u8FD1\u6709\u91C7\u6837":"\u672A\u77E5"),r(a?"unknown":p?"success":h?"stale":"unknown"),o("collector-detail",a?"\u4E34\u65F6\u5408\u6210\u8BB0\u5F55\uFF1B\u672A\u8FD0\u884C\u771F\u5B9E\u91C7\u96C6\u5668":p?"\u8FDB\u7A0B\u662F\u5426\u4ECD\u8FD0\u884C\uFF1A\u672A\u9A8C\u8BC1":t?"\u65E0\u6CD5\u786E\u8BA4\u5F53\u524D\u76D1\u63A7\u72B6\u6001":s?.state==="no_data"?"\u5C1A\u65E0\u91C7\u96C6\u8BB0\u5F55":"\u6570\u636E\u4E0D\u65B0\u9C9C\u6216\u672A\u63D0\u4F9B"),n("sample-time").title=pe(f)?Xe(f):"",o("sample-time",pe(f)?new Date(f*1e3).toLocaleTimeString("zh-CN",{hour12:!1,hour:"2-digit",minute:"2-digit",second:"2-digit"}):"\u2014"),o("sample-age",_===null?"\u6682\u65E0\u91C7\u6837\u65F6\u95F4":"".concat(cn(_),"\u524D \xB7 \u672C\u5730\u65F6\u533A"));let w=(e?.incidents||[]).slice(0,100),m=w.filter($=>!pe($.recovered_at)&&!$.end_reason).length;o("incident-count",p?String(m):"\u672A\u77E5");let E=w.reduce(($,Y)=>Y.end_reason==="recovered"&&pe(Y.recovered_at)?Math.max($,Y.recovered_at):$,-1/0),b=p&&!m&&pe(E),k="\u4EC5\u7EDF\u8BA1\u8FD4\u56DE\u8BB0\u5F55\uFF0C\u975E\u5B8C\u6574\u5386\u53F2\u603B\u6570";o("incident-note",b?"\u6700\u8FD1\u6062\u590D ".concat(Ec(E)," \xB7 ").concat(k):k),n("incident-note").title=b?Xe(E):"";let x=new Map;for(let $ of e?.samples||[])x.has($.id)||x.set($.id,$);return{samples:Array.from(x.values()).slice(0,100),incidents:w,gaps:(e?.gaps||[]).slice(0,100),fresh:p,recent:d}}function $c(){let e=Ai({samples:[],incidents:[],gaps:[],fresh:!1,recent:()=>!1}),t={view:e};return xr(Gs,{target:document.getElementById("paths"),props:t}),xr(js,{target:document.getElementById("gaps"),props:t}),xr(Ws,{target:document.getElementById("probe-list"),props:t}),xr(Ks,{target:document.getElementById("incident-list"),props:t}),e.set}return hl(Tc);})();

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
    } else if (kind === 'dot-filled') svg.append(svgNode('circle', { cx: '7', cy: '7', r: '3.5', fill: 'currentColor' }));
    else if (kind === 'dot-hollow') svg.append(svgNode('circle', { ...stroke, cx: '7', cy: '7', r: '3.2' }));
    else {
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
    list.append(buildExitChoice('custom', '自定义地址', '手写 Tailnet IP，端口用上面的输入，不从通告里猜测', !matched));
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
    // Preserve an in-progress rename across read-only polling refreshes.
    if (canManage && !pendingChannel && $('channel-list').contains(document.activeElement) && document.activeElement.matches('input')) return;
    $('channel-list').replaceChildren();
    const channels = (sources?.sources || []).slice(0, 32);
    if (!channels.length) $('channel-list').append(make('p', canManage ? '尚无通道，可先保存通道配置。' : '只读环境不读取私有通道配置。', 'muted'));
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
    if (!probes.length) box.append(make('p', '尚未配置探测项；显式添加并保存后，显式采集才会发起真实探测。', 'muted'));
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
    configLoading = true;
    try {
      const response = await fetch('/api/config', { cache: 'no-store', credentials: 'same-origin', headers: { Accept: 'application/json' } });
      const data = await response.json().catch(() => null);
      if (!response.ok || data?.schema_version !== 1 || typeof data.config !== 'object') throw new Error('failed');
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
    text('sidebar-mode', canControl ? '观察与出口控制' : configManagementEnabled() ? '观察与配置编辑' : '只读观察模式');
    $('demo-notice').hidden = !demoMode;
    const platformName = { macos: 'macOS', linux: 'Linux', windows: 'Windows', unsupported: '未支持的平台' }[capabilities?.platform];
    const configHint = configManagementEnabled() ? '；监控配置可在「设置与帮助」页编辑。' : '。';
    const daemonHint = capabilities?.daemon === true ? '；常驻守护运行中' : '；常驻守护可选（nmd macos daemon）';
    const platformNote = capabilities?.platform === 'macos'
      ? ` · systemd 与网络管理不支持${daemonHint}；不读取出口来源配置${configHint}`
      : capabilities?.platform === 'windows'
        ? ` · 计划任务在登录后采集；不管理系统网络或出口来源${configHint}`
        : '';
    text('platform-capabilities', platformName ? `${platformName} · ${canControl ? '本机出口控制' : configManagementEnabled() ? '只读诊断与配置编辑' : '只读面板'}${platformNote}` : '平台能力未知。');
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
    text('egress-active', sources?.controller === 'observed' && sources?.active ? `当前出口：${displayOf(sources.active)}` : '当前出口未知或尚未应用来源配置');
    $('egress-sources').replaceChildren();
    for (const source of (sources?.sources || []).slice(0, 32)) {
      $('egress-sources').append(make('p', `${channelLabel(source)} · ${connectionLabel(source.kind)} · ${source.node_count} 个缓存节点`, 'muted'));
    }
    const auto = sources?.auto || null;
    const runtime = snapshot?.collector?.auto_runtime || null;
    const candidates = Array.isArray(auto?.candidates) ? auto.candidates : [];
    const targetName = Number.isInteger(runtime?.target) ? ` · 当前目标：候选 ${runtime.target + 1}` : '';
    const cooldownLeft = finite(runtime?.cooldown_remaining) && runtime.cooldown_remaining > 0
      ? ` · 切换冷却剩 ${runtime.cooldown_remaining} 周期` : '';
    const activeChannel = sources?.sources?.find(channel => nodes.some(node => node.id === sources.active && node.source === channel.id));
    text('egress-current-name', sources?.controller === 'observed' && sources?.active ? `${activeChannel ? channelLabel(activeChannel) + ' · ' : ''}${displayOf(sources.active)}` : '未知');
    text('egress-current-id', sources?.active || '—');
    text('egress-current-mode', auto
      ? (auto.paused ? '自动 · 已暂停（手动接管）'
        : auto.enabled ? `自动 · ${candidates.length} 个候选 · 首选 ${displayOf(candidates[0]?.node)}${targetName}` : '手动 · 自动已停用')
      : '手动选择');
    renderDiagnose();
    $('egress-node-list').replaceChildren();
    if (!canControl && !nodes.length) $('egress-node-list').append(empty('此环境仅提供只读诊断，不读取出口来源或启用控制。'));
    else if (!nodes.length && sources) $('egress-node-list').append(empty('暂无缓存节点；请在通道列表点击「更新订阅」，或使用 nmd source refresh。'));
    else if (sources) for (const source of (sources.sources || []).slice(0, 32)) {
      const group = make('article', undefined, 'card');
      group.append(make('h2', `${channelLabel(source)} · ${connectionLabel(source.kind)} · ${source.node_count} 个节点`));
      for (const node of nodes.filter(item => item.source === source.id)) {
        const active = sources.active === node.id;
        const row = make('div', undefined, 'node-row' + (active ? ' active' : '') + (canDeploy ? ' with-deployment' : ''));
        const select = make('button', undefined, 'node-select');
        select.type = 'button'; select.dataset.node = node.id; select.disabled = pendingSelect || deploymentBusy() || !canControl;
        const dot = make('span', undefined, 'node-dot');
        dot.append(statusIcon(active ? 'dot-filled' : 'dot-hollow'));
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
          row.append(apply);
        }
        row.append(delay, result);
        group.append(row);
      }
      $('egress-node-list').append(group);
    }
    const candidatesText = candidates.length
      ? candidates.map((pin, index) => `候选${index + 1} ${displayOf(pin.node)}${runtime?.target === index ? ' ●当前' : ''}`).join(' · ')
      : '';
    const currentPin = Number.isInteger(runtime?.target) ? candidates[runtime.target] : null;
    const healthLead = runtime?.state === 'active' ? '健康' : '';
    const stateLead = runtime?.state && runtime.state !== 'active' ? (runtimeStateNames[runtime.state] || '') : '';
    const enabledLine = ['运行中', healthLead, currentPin ? `当前 ${displayOf(currentPin.node)}` : '', candidatesText, stateLead]
      .filter(Boolean).join(' · ') + cooldownLeft;
    text('auto-state', !sources ? '通道数据不可用。' : !auto ? '自动切换未启用。'
      : auto.paused ? '已暂停：手动选择优先；明确恢复后才继续评估原有候选。'
      : auto.enabled ? enabledLine : '已停用。');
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
    renderViews(NmdRead.overview(snapshot, failure, placeCollectorMark));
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
  const subtitles = {
    overview: '区分访问路径，以实际探测证据观察网络。',
    probes: '每条探测先看毫秒分解，原始记录收在证据里。',
    incidents: '已记录事件的起止、恢复和证据。',
    egress: '当前出口、节点切换和通道配置。',
    help: '本面板能做的事，以及它故意不做的事。',
  };
  document.querySelectorAll('[data-page]').forEach(button => button.addEventListener('click', () => {
    document.querySelectorAll('.page').forEach(page => { page.hidden = page.id !== button.dataset.page; });
    document.querySelectorAll('[data-page]').forEach(nav => {
      nav.classList.toggle('active', nav === button);
      if (nav === button) nav.setAttribute('aria-current', 'page'); else nav.removeAttribute('aria-current');
    });
    text('page-title', titles[button.dataset.page]);
    text('page-subtitle', subtitles[button.dataset.page]);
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
