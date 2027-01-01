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
"use strict";var NmdRead=(()=>{var zo=Object.defineProperty;var kl=Object.getOwnPropertyDescriptor;var Al=Object.getOwnPropertyNames;var Nl=Object.prototype.hasOwnProperty;var da=e=>{throw TypeError(e)};var Rl=(e,t,r)=>t in e?zo(e,t,{enumerable:!0,configurable:!0,writable:!0,value:r}):e[t]=r;var Cl=(e,t)=>{for(var r in t)zo(e,r,{get:t[r],enumerable:!0})},Ol=(e,t,r,n)=>{if(t&&typeof t=="object"||typeof t=="function")for(let o of Al(t))!Nl.call(e,o)&&o!==r&&zo(e,o,{get:()=>t[o],enumerable:!(n=kl(t,o))||n.enumerable});return e};var Dl=e=>Ol(zo({},"__esModule",{value:!0}),e);var P=(e,t,r)=>Rl(e,typeof t!="symbol"?t+"":t,r),ji=(e,t,r)=>t.has(e)||da("Cannot "+r);var l=(e,t,r)=>(ji(e,t,"read from private field"),r?r.call(e):t.get(e)),B=(e,t,r)=>t.has(e)?da("Cannot add the same private member more than once"):t instanceof WeakSet?t.add(e):t.set(e,r),Y=(e,t,r,n)=>(ji(e,t,"write to private field"),n?n.call(e,r):t.set(e,r),r),S=(e,t,r)=>(ji(e,t,"access private method"),r);var Kc={};Cl(Kc,{capabilities:()=>pl,date:()=>nt,finite:()=>_e,installTheme:()=>wl,mountViews:()=>Wc,overview:()=>xl,postJSON:()=>ml,snapshot:()=>vl});var g=!1;var _r=Array.isArray,pa=Array.prototype.indexOf,dr=Array.prototype.includes,En=Array.from,Wi=Object.keys,xe=Object.defineProperty,Ge=Object.getOwnPropertyDescriptor,Ki=Object.getOwnPropertyDescriptors,Xi=Object.prototype,va=Array.prototype,Qr=Object.getPrototypeOf,Zi=Object.isExtensible;var je=()=>{};function Go(e){for(var t=0;t<e.length;t++)e[t]()}function jo(){var e,t,r=new Promise((n,o)=>{e=n,t=o});return{promise:r,resolve:e,reject:t}}function Ji(e,t){if(Array.isArray(e))return e;if(t===void 0)return Array.from(e);if(!(Symbol.iterator in Object(e))){let n=Math.min(t,e.length);return Array.from({length:n},(o,i)=>e[i])}let r=[];for(let n of e)if(r.push(n),r.length===t)break;return r}var We=Symbol("$state"),Wo=Symbol("component"),no=Symbol("legacy props"),Ko=Symbol("proxy path"),Qi=Symbol("attributes"),oo=Symbol("class"),es=Symbol("style"),io=Symbol("text");var ts=Symbol("hmr anchor"),$n=new class extends Error{constructor(){super(...arguments);P(this,"name","StaleReactionError");P(this,"message","The reaction that called `getAbortSignal()` was re-run or destroyed")}},rs=!!globalThis.document?.contentType&&globalThis.document.contentType.includes("xml"),so=1,Or=3,ot=8,Xo=11,ma={fragment:Xo,element:so,text:Or,comment:ot};var xt={};var oe=Symbol("uninitialized"),Rt=Symbol("filename");var Zo="http://www.w3.org/1999/xhtml",Tn="http://www.w3.org/2000/svg",Jo="http://www.w3.org/1998/Math/MathML";var Dr="font-weight: bold",Mr="font-weight: normal";function ha(e){g?console.warn("%c[svelte] await_reactivity_loss\n%cDetected reactivity loss when reading `".concat(e,"`. This happens when state is read in an async function after an earlier `await`\nhttps://svelte.dev/e/await_reactivity_loss"),Dr,Mr):console.warn("https://svelte.dev/e/await_reactivity_loss")}function ga(e,t){g?console.warn("%c[svelte] await_waterfall\n%cAn async derived, `".concat(e,"` (").concat(t,") was not read immediately after it resolved. This often indicates an unnecessary waterfall, which can slow down your app\nhttps://svelte.dev/e/await_waterfall"),Dr,Mr):console.warn("https://svelte.dev/e/await_waterfall")}function wa(){g?console.warn("%c[svelte] derived_inert\n%cReading a derived belonging to a now-destroyed effect may result in stale values\nhttps://svelte.dev/e/derived_inert",Dr,Mr):console.warn("https://svelte.dev/e/derived_inert")}function xa(){g?console.warn("%c[svelte] flush_sync_ignored\n%cIn Svelte 6, `flushSync` will be a no-op while updates are being processed. Its callback will still run, but pending updates will not be flushed by this call. Using the `experimental.async` flag opts into this behaviour today\nhttps://svelte.dev/e/flush_sync_ignored",Dr,Mr):console.warn("https://svelte.dev/e/flush_sync_ignored")}function en(e){g?console.warn("%c[svelte] hydration_mismatch\n%c".concat(e?"Hydration failed because the initial UI does not match what was rendered on the server. The error occurred near ".concat(e):"Hydration failed because the initial UI does not match what was rendered on the server","\nhttps://svelte.dev/e/hydration_mismatch"),Dr,Mr):console.warn("https://svelte.dev/e/hydration_mismatch")}function ya(){g?console.warn("%c[svelte] lifecycle_double_unmount\n%cTried to unmount a component that was not mounted\nhttps://svelte.dev/e/lifecycle_double_unmount",Dr,Mr):console.warn("https://svelte.dev/e/lifecycle_double_unmount")}function Qo(e){g?console.warn("%c[svelte] state_proxy_equality_mismatch\n%cReactive `$state(...)` proxies and the values they proxy have different identities. Because of this, comparisons with `".concat(e,"` will produce unexpected results\nhttps://svelte.dev/e/state_proxy_equality_mismatch"),Dr,Mr):console.warn("https://svelte.dev/e/state_proxy_equality_mismatch")}function ba(){g?console.warn("%c[svelte] svelte_boundary_reset_noop\n%cA `<svelte:boundary>` `reset` function only resets the boundary the first time it is called\nhttps://svelte.dev/e/svelte_boundary_reset_noop",Dr,Mr):console.warn("https://svelte.dev/e/svelte_boundary_reset_noop")}var N=!1;function le(e){N=e}var O;function X(e){if(e===null)throw en(),xt;return O=e}function Ke(){return X($e(O))}function H(e){if(N){if($e(O)!==null)throw en(),xt;O=e}}function An(e=1){if(N){for(var t=e,r=O;t--;)r=$e(r);O=r}}function tr(e=!0){for(var t=0,r=O;;){if(ye(r)===ot){var n=it(r)??"";if(n==="]"){if(t===0)return r;t-=1}else(n==="["||n==="[!"||n.startsWith("[?")||n[0]==="["&&!isNaN(Number(n.slice(1))))&&(t+=1)}var o=$e(r);e&&pr(r),r=o}}function tn(e){if(!e||ye(e)!==ot)throw en(),xt;return it(e)??""}function ti(e){return e===this.v}function fo(e,t){return e!=e?t==t:e!==t||e!==null&&typeof e=="object"||typeof e=="function"}function ri(e){return!fo(e,this.v)}function Ea(e){if(g){let t=new Error("invariant_violation\nAn invariant violation occurred, meaning Svelte's internal assumptions were flawed. This is a bug in Svelte, not your app \u2014 please open an issue at https://github.com/sveltejs/svelte, citing the following message: \"".concat(e,'"\nhttps://svelte.dev/e/invariant_violation'));throw t.name="Svelte error",t}else throw new Error("https://svelte.dev/e/invariant_violation")}function Ta(e){if(g){let t=new Error("custom_renderer_unsupported_operation\n`".concat(e,"` is not supported when rendering with a custom renderer\nhttps://svelte.dev/e/custom_renderer_unsupported_operation"));throw t.name="Svelte error",t}else throw new Error("https://svelte.dev/e/custom_renderer_unsupported_operation")}function Sa(){if(g){let e=new Error("derived_references_self\nA derived value cannot reference itself recursively\nhttps://svelte.dev/e/derived_references_self");throw e.name="Svelte error",e}else throw new Error("https://svelte.dev/e/derived_references_self")}function ns(e,t,r){if(g){let n=new Error("each_key_duplicate\n".concat(r?"Keyed each block has duplicate key `".concat(r,"` at indexes ").concat(e," and ").concat(t):"Keyed each block has duplicate key at indexes ".concat(e," and ").concat(t),"\nhttps://svelte.dev/e/each_key_duplicate"));throw n.name="Svelte error",n}else throw new Error("https://svelte.dev/e/each_key_duplicate")}function ka(e,t,r){if(g){let n=new Error("each_key_volatile\nKeyed each block has key that is not idempotent \u2014 the key for item at index ".concat(e," was `").concat(t,"` but is now `").concat(r,"`. Keys must be the same each time for a given item\nhttps://svelte.dev/e/each_key_volatile"));throw n.name="Svelte error",n}else throw new Error("https://svelte.dev/e/each_key_volatile")}function Aa(){if(g){let e=new Error("effect_update_depth_exceeded\nMaximum update depth exceeded. This typically indicates that an effect reads and writes the same piece of state\nhttps://svelte.dev/e/effect_update_depth_exceeded");throw e.name="Svelte error",e}else throw new Error("https://svelte.dev/e/effect_update_depth_exceeded")}function Na(){if(g){let e=new Error("hydration_failed\nFailed to hydrate the application\nhttps://svelte.dev/e/hydration_failed");throw e.name="Svelte error",e}else throw new Error("https://svelte.dev/e/hydration_failed")}function os(){if(g){let e=new Error("invalid_bundler_config\nSvelte's DOM operations have not been initialized. This can happen if a bundler incorrectly removes side-effect-only imports. Check the `sideEffects` setting in your package.json\nhttps://svelte.dev/e/invalid_bundler_config");throw e.name="Svelte error",e}else throw new Error("https://svelte.dev/e/invalid_bundler_config")}function Ra(e){if(g){let t=new Error("props_invalid_value\nCannot do `bind:".concat(e,"={undefined}` when `").concat(e,"` has a fallback value\nhttps://svelte.dev/e/props_invalid_value"));throw t.name="Svelte error",t}else throw new Error("https://svelte.dev/e/props_invalid_value")}function Ca(e){if(g){let t=new Error("rune_outside_svelte\nThe `".concat(e,"` rune is only available inside `.svelte` and `.svelte.js/ts` files\nhttps://svelte.dev/e/rune_outside_svelte"));throw t.name="Svelte error",t}else throw new Error("https://svelte.dev/e/rune_outside_svelte")}function Oa(){if(g){let e=new Error("state_descriptors_fixed\nProperty descriptors defined on `$state` objects must contain `value` and always be `enumerable`, `configurable` and `writable`.\nhttps://svelte.dev/e/state_descriptors_fixed");throw e.name="Svelte error",e}else throw new Error("https://svelte.dev/e/state_descriptors_fixed")}function Da(){if(g){let e=new Error("state_prototype_fixed\nCannot set prototype of `$state` object\nhttps://svelte.dev/e/state_prototype_fixed");throw e.name="Svelte error",e}else throw new Error("https://svelte.dev/e/state_prototype_fixed")}function Ma(){if(g){let e=new Error("state_unsafe_mutation\nUpdating state inside `$derived(...)`, `$inspect(...)` or a template expression is forbidden. If the value should not be reactive, declare it without `$state`\nhttps://svelte.dev/e/state_unsafe_mutation");throw e.name="Svelte error",e}else throw new Error("https://svelte.dev/e/state_unsafe_mutation")}function Ia(){if(g){let e=new Error("svelte_boundary_reset_onerror\nA `<svelte:boundary>` `reset` function cannot be called while an error is still being handled\nhttps://svelte.dev/e/svelte_boundary_reset_onerror");throw e.name="Svelte error",e}else throw new Error("https://svelte.dev/e/svelte_boundary_reset_onerror")}var D=!1,Ir=!1,Pt=!1,j=!1;var rn=[];function Fa(){var e=rn;rn=[],Go(e)}function Ye(e){if(rn.length===0&&!nn){var t=rn;queueMicrotask(()=>{t===rn&&Fa()})}rn.push(e)}function Pa(){for(;rn.length>0;)Fa()}var Il=-7169;function ue(e,t){e.f=e.f&Il|t}function Lr(e){(e.f&512)!==0||e.edges===null?ue(e,1024):ue(e,4096)}function Bt(e){let t=new Error,r=Ll();return r.length===0?null:(r.unshift("\n"),xe(t,"stack",{value:r.join("\n")}),xe(t,"name",{value:e}),t)}function Ll(){let e=Error.stackTraceLimit;Error.stackTraceLimit=1/0;let t=new Error().stack;if(Error.stackTraceLimit=e,!t)return[];let r=t.split("\n"),n=[];for(let o=0;o<r.length;o++){let i=r[o],s=i.replaceAll("\\","/");if(i.trim()!=="Error"){if(i.includes("validate_each_keys"))return[];s.includes("svelte/src/internal")||s.includes("node_modules/.vite")||n.push(i)}}return n}function lo(e,t){if(!g)throw new Error("invariant(...) was not guarded by if (DEV)");e||Ea(t)}var W=null;function vr(e){W=e}var Yt=null;function Nn(e){Yt=e}var Vt=null;function ni(e){Vt=e}function yt(e,t=!1,r){W={p:W,i:!1,c:null,e:null,s:e,x:null,r:A,l:Ir&&!t?{s:null,u:null,$:[]}:null},g&&(W.function=r,Vt=r)}function bt(e){var t=W,r=t.e;if(r!==null){t.e=null;for(var n of r)Ya(n)}return e!==void 0&&(t.x=e),t.i=!0,W=t.p,g&&(Vt=W?.function??null),oi(e)}function oi(e={}){return xe(e,Wo,{value:!0}),e}function Ht(){return!Ir||W!==null&&W.l===null}var $=null;function is(e){$=e}var si=0,ii=[];function De(e){var t=$;return $=e,si+=1,N&&e!==null&&(le(!1),ii.push(si)),t}function Me(e){ii[ii.length-1]===si&&(ii.pop(),le(!0)),si-=1,$=e}function ai(e,t,r,n){var o=A,i=t.map(Ht()?Fr:on);if(g&&i.forEach((_,d)=>{_.label=t[d].toString().replace("() => ","").replaceAll("$.eager(() => ","$state.eager(").replace(/\$\.get\((.+?)\)/g,(p,w)=>w)}),!D){n(i);return}var s=e.filter(_=>!_.settled);if(s.length>0){var a=Va(),f=ss(),c=s.length===1?s[0].promise:Promise.all(s.map(_=>_.promise));c.then(()=>{if((o.f&16384)===0){a(s[0].run.get_batch());try{m()}catch(_){st(_,o)}uo()}}).finally(f)}else m();function m(){if(!e.some(p=>p.failed)){if(r.length===0){n(i);return}var _=r.map(p=>Ha(p)),d=null;ft(()=>{for(var p of _)if(qa(p)){v(p);return}d!==null?R.revalidate_branch(d):d=me(()=>{try{n([...i,..._])}catch(w){st(w,o)}})},65536)}}}function Va(){var e=A,t=C,r=W,n=R,o=j?$:null;if(g)var i=Yt;return function(a=n){Re(e),ke(t),vr(r),j&&is(o),a!==null&&(e.f&16384)===0&&Xe(a).activate(),g&&(as(null),Nn(i))}}var Fl=!1;function uo(e=!0){Fl=!1,Re(null),ke(null),vr(null),j&&is(null),e&&R?.deactivate(),g&&(as(null),Nn(null))}var fi=null;function ss(){var e=A,t=e.b,r=Xe(R);return r.increment(e),t?.update_effect_pending(1),()=>{t?.update_effect_pending(-1),Xe(r).decrement(e)}}function Xe(e){for(;e.merged!==null;)e=e.merged;return e}function Ua(e){return"{".concat(e.toString().replace(/^async \(\) => /,"").replace(/^\(/,"").replace(/\$\.get\((.+?)\)/g,(t,r)=>r).replace(/\$\.track_reactivity_loss\((.+?)\)\(\)/g,(t,r)=>r).replace(/\)$/,""),"}")}var mt=null;function as(e){mt=e}var _o=new Set;function Fr(e){var t=2050;A!==null&&(A.f|=524288);let r={ctx:W,deps:null,dv:null,edges:null,effects:null,equals:ti,f:t,fn:e,reactions:null,rv:0,v:oe,wv:0,parent:A,ac:null};return g&&Pt&&(r.created=Bt("created at")),r}var Ut=Symbol("obsolete");function Ha(e,t,r,n){var o=ht(oe);o.f|=4194304,g&&(o.label=t??Ua(e));var i=new Set,s=fi,a=s&&R,f=s&&[];function c(m=!1){var _=f;if(_!==null){f=m?null:[],m&&(a=null);for(let d of _)d()}}return fs(()=>{var m=A;g&&(mt={effect:m,effect_deps:new Set,warned:!1});var _=jo();try{var d=e();if(d===oe)return;var p=Promise.resolve(d),w=pt?.signal;p.then(b=>{uo(),w?.aborted||_.resolve(b)},b=>{uo(),!(w?.aborted||b===$n&&s===null)&&_.reject(b===$n?Ut:b)})}catch(b){_.reject(b)}if(g){if(mt){if(m.deps!==null)for(let b=0;b<dt;b+=1)mt.effect_deps.add(m.deps[b]);if(fe!==null)for(let b=0;b<fe.length;b+=1)mt.effect_deps.add(fe[b])}mt=null}var E=R,u=ss();E.async_deriveds.get(m)?.reject(Ut),i.add(_),E.async_deriveds.set(m,_);let h=(b,T=void 0)=>{if(g&&(lo(se===null,"Batch is currently active"),mt=null),f!==null&&T!==Ut&&(a??(a=E),Xe(E)!==Xe(a))){f.push(()=>{var y=(m.f&16384)!==0||(E.linked?E.async_deriveds.get(m)!==_:!Xe(E).linked);h(b,y?Ut:T)});return}if(u(),i.delete(_),T){if(f!==null&&a!==null&&(i.size>0||T===Ut)&&Xe(a)===Xe(E)&&Xe(E).async_deriveds.get(m)===_){a=null,c();return}else if(T===Ut)return}var x=o.equals(b)&&!T&&(o.f&8388608)===0;Xe(E).capture(o,T??b,x,!!T),s!==null&&(s.switch(E),s.continued.push(()=>c(!0)),s=null),n?.(T),n=void 0,g&&r!==void 0&&!o.equals(b)&&(_o.add(o),setTimeout(()=>{_o.has(o)&&(m.f&16384)===0&&(ga(o.label,r),_o.delete(o))}))};_.promise.then(h,b=>h(null,b||"unknown"))}),Le(()=>{n?.(Ut),n=void 0;for(let m of i)m.reject(Ut);f!==null&&queueMicrotask(()=>c(!0))}),o}function qa(e){return(F?.get(e)??e).v===oe}function ge(e){let t=Fr(e);return D||ui(t),t}function on(e){let t=Fr(e);return t.equals=ri,t}function Pl(e){var t=e.effects;if(t!==null){e.effects=null;for(var r=0;r<t.length;r+=1)we(t[r])}}var ls=[];function On(e){var t=A,r=e.parent;if(!_t&&r!==null&&e.v!==oe&&(r.f&24576)!==0)return wa(),Lr(e),e.v;g&&dr.call(ls,e)&&Sa(),Re(r);var n=mr;g&&(us(new Set),ls.push(e));try{return Pl(e),_s(e)}finally{Re(t),g&&(us(n),ls.pop())}}function Dn(e){var t=e;if(Pr(t)){var r=se?.records,n=r?.get(t);n!==void 0&&po(n.deps,n.dv)?(r.delete(t),_i(t,n)):On(t)}}function Mn(e){var t=ct,r=t.get(e);if(r!==void 0||lt!==null&&(e.f&512)===0&&(r=Ga(e),r!==void 0))return r;var n=In,o=se,i=F.get(e),s=i??e,a=i===void 0?(e.f&67108864)!==0:i.assigned,f=o.get_record(e);return a&&!ci((f??e).deps,s.wv)?r=s:f!==void 0&&po(f.deps,f.dv)?r=f:i===void 0&&!a&&e.dv!==null&&po(e.deps,e.dv)?r=e:(On(e),r=o.records?.get(e)??e),(e.f&512)!==0?t.set(e,r):lt!==null&&ja(e,r,n),r}function za(e){if(e.effects!==null)for(let t of e.effects)(t.teardown||(t.f&134217728)!==0)&&(t.teardown?.(),mo(t),t.fn!==null&&(t.teardown=je),ho(t),vo(t))}function cs(e){if(e.effects!==null)for(let t of e.effects)t.teardown&&t.fn!==null&&or(t)}var Fe=null,sn=null,R=null,di=null,ce=null;function bi(e){ce=e}function yo(e){var t=ce={reverted_values:new Map(ce?.reverted_values),derived_cache:new Map,parent:ce};for(let[r,n]of e??[])t.reverted_values.set(r,n);return t}function Ts(e){for(var t=ce;t!==null;t=t.parent)t.reverted_values.delete(e),t.derived_cache.clear()}var F=null,ct=null,se=null,ps=null,pi=new Set,Yr=new Set,nn=!1,un=null,wo=null,Wa=0,xo=new Set,an=null,ds=0,Yl=1,vi=null,Ka=0,vs=[],wi=[];function Ja(e){for(let t=wi.length-1;t>=0;t--)e.wv>=wi[t]&&vs[t].push(e)}var bo,Eo,Je,Gt,Fn,jt,Qe,gr,Br,$o,ln,k,ms,Ln,Qa,hs,ef,gs,tf,rf,ws,xs,hi,zt,nf,ys,gi,bs,of,go,xi=class xi{constructor(){B(this,k);P(this,"id",Yl++);P(this,"started",!1);P(this,"linked",!0);P(this,"prev",null);P(this,"next",null);P(this,"async_deriveds",new Map);P(this,"current",new Map);P(this,"previous",new Map);P(this,"records",null);P(this,"folded",[]);B(this,bo,null);B(this,Eo,null);B(this,Je,new Map);B(this,Gt,[]);B(this,Fn,null);B(this,jt,new Map);B(this,Qe,[]);B(this,gr,new Set);B(this,Br,new Set);P(this,"is_fork",!1);P(this,"merged",null);P(this,"merge_requests",new Set);B(this,$o,!1);B(this,ln,!1);sn===null?Fe=sn=this:(sn.next=this,this.prev=sn),sn=this}is_skipped(t){for(var r=t;r!==null;r=r.parent)if(S(this,k,Ln).call(this,r))return!0;return!1}is_blocked_by(t,r=null){if(!D)return!1;for(var n=t;n!==null&&n!==r;n=n.parent)if(S(this,k,Ln).call(this,n)||(n.f&16512)===128&&n.b.is_pending)return!1;return n===r}is_boundary_ready(t){if(!D)return!0;for(var r=t;r!==null;r=r.parent)if((r.f&24576)!==0||S(this,k,Ln).call(this,r))return!1;for(var n=Fe;n!==null;n=n.next)if(!(n!==this&&!l(n,$o))){for(let o of l(n,Je).keys())if(this.is_blocked_by(o,t))return!1}return!0}skip_effect(t){l(this,gr).add(t),l(this,Br).delete(t)}unskip_effect(t){(l(this,gr).delete(t)||!l(this,Br).has(t)&&((t.f&33554432)!==0||this.folded.some(r=>l(r,gr).has(t))))&&this.revalidate_branch(t),l(this,Br).add(t)}get has_skipped_branches(){return l(this,gr).size>0}unskip_new_effect(t){l(this,Br).add(t)}revalidate_branch(t){for(var r=t.first;r!==null;r=r.next){var n=r.f;(n&24576)===0&&!S(this,k,Ln).call(this,r)&&((n&131168)===0&&r.fn!==null&&this.schedule(r,4096),this.revalidate_branch(r))}}capture(t,r,n,o=!1,i=null){var s=this.previous.get(t),a=Ul(this,t);s===void 0&&(s=a?.previous.get(t),s===void 0&&(t.v!==oe||(t.f&4194306)===0)&&(s={v:t.v,wv:t.wv,e:(t.f&8388608)!==0,assigned:(t.f&67108864)!==0}),s!==void 0&&this.previous.set(t,s)),_t?Ts(t):s!==void 0&&(ce?.reverted_values.set(t,s),ce?.derived_cache.clear());var f={v:r,wv:n?t.wv:ko(),e:o,assigned:(t.f&2)!==0,async:(t.f&4194304)!==0};this.current.set(t,f),mi&&(fn??(fn=new Set)).add(t),F?.set(t,f),n&&So(),ct?.delete(t),!this.is_fork&&a!==null&&a.previous.set(t,f),!this.is_fork&&!n&&a===null&&zl(t,f),n||(an=null,ds=0,this.mark(t,2048,i),an=null,$s&&mr.size>0&&Ei===0&&Ss())}deactivate(){R=di=F=ct=se=null}flush(){var r;var t=yo(this.previous);try{if(S(this,k,hs).call(this),pi.size>0)for(let n of pi)pi.delete(n),n.linked&&!l(n,ln)&&S(r=n,k,hs).call(r)}finally{if(Wa=0,ps=null,un=null,wo=null,ce=t.parent,this.deactivate(),g){for(let n of xo)n.updated=null;xo.clear()}}}discard(){S(this,k,ys).call(this,l(this,Eo));for(let t of this.async_deriveds.values())t.reject(Ut);S(this,k,go).call(this),l(this,Fn)?.resolve()}commit_writes(){D&&(Y(this,$o,!0),S(this,k,nf).call(this),this.linked&&this.prev!==null&&S(this,k,of).call(this))}increment(t){if(D){var r=l(this,Je).get(t)??0;l(this,Je).set(t,r+1)}}decrement(t){D&&(l(this,Gt).push(t),!l(this,ln)&&(Y(this,ln,!0),Ye(()=>{Y(this,ln,!1),this.linked&&this.flush()})))}oncommit(t){(l(this,bo)??Y(this,bo,new Map)).set(t,xr?.size?xr:null)}ondiscard(t){(l(this,Eo)??Y(this,Eo,new Map)).set(t,xr?.size?xr:null)}settled(){return(l(this,Fn)??Y(this,Fn,jo())).promise}static ensure(){if(R===null){let t=R=new xi;di===null&&!nn&&Ye(()=>{t.started||t.flush()})}return R}activate(){var t;if(R=this,se=this,vi!==this.id&&(vi=null),!D){F=ct=null;return}if(this.folded=[],!this.is_fork&&this.prev===null&&this.next===null){F=ct=null;return}F=new Map(this.current),ct=new Map;for(let r=Fe;r!==null;r=r.next)if(!(r===this||r.is_fork))if(r.id<this.id&&S(t=r,k,ws).call(t,this))this.folded.push(r);else for(let[n,o]of r.previous)!F.has(n)&&((n.f&2)!==0||!n.equals(o.v))&&F.set(n,o)}get_record(t){for(var r=this.records?.get(t),n=this.folded.length;r===void 0&&n--;)r=this.folded[n].records?.get(t);return r}mark(t,r,n=null){var o=t.reactions;if(o!==null){var i=Ht(),s=o.length;if(ds+=s,ds>1e5&&an===null&&(an=new Set),an!==null){if(an.has(t))return;an.add(t)}for(var a=0;a<s;a++){var f=o[a],c=f.f;if(!(!i&&f===A)){var m=(c&2048)===0;if($s&&(c&131072)!==0)this.is_fork||(m&&ue(f,r),mr.add(f));else if((c&2)!==0){m&&ue(f,r);var _=f;ct?.delete(_),this.mark(_,4096,n)}else if(m){var d=f;(c&16)!==0&&hr!==null&&(ue(d,r),hr.add(d)),n!==null?(ue(d,r),n.push(d)):this.schedule(d,r)}}}}}schedule(t,r){if(ps=t,di===this||!this.started&&!this.is_fork&&t===C){S(this,k,gi).call(this,t,r);return}if(!this.started&&!this.is_fork&&this.prev===null&&this.next===null&&se===null){S(this,k,gi).call(this,t,r);return}(t.f&2097152)===0&&(r=4096),S(this,k,hi).call(this,t,r)}};bo=new WeakMap,Eo=new WeakMap,Je=new WeakMap,Gt=new WeakMap,Fn=new WeakMap,jt=new WeakMap,Qe=new WeakMap,gr=new WeakMap,Br=new WeakMap,$o=new WeakMap,ln=new WeakMap,k=new WeakSet,ms=function(){if(!D)return!1;if(this.is_fork)return!0;for(let t of l(this,Je).keys())if(this.is_blocked_by(t))return!0;return!1},Ln=function(t){return l(this,gr).has(t)||(t.f&33554432)!==0&&!l(this,Br).has(t)},Qa=function(t){var r=[];for(let s of l(this,Qe))if(!((s.f&24576)!==0||(s.f&6144)===0)){for(var n=s,o=!1;n.parent!==null;){n=n.parent;var i=n.f;if((i&96)!==0){if(n.wv===t){o=!0;break}n.wv=t}}o||r.push(n)}return Y(this,Qe,[]),r},hs=function(){var r;for(var t=this;t!==null;)t=S(r=t,k,ef).call(r)},ef=function(){var b,T;if(R=di=this,l(this,Gt).length>0){for(let x of l(this,Gt)){var t=l(this,Je).get(x)??0;t<=1?l(this,Je).delete(x):l(this,Je).set(x,t-1)}l(this,Gt).length=0}if(ce?.derived_cache.clear(),D&&this.started&&vi!==this.id&&S(this,k,gs).call(this,this.current.keys()),this.started=!0,vi=this.id,l(this,jt).size>0){for(let[x,y]of l(this,jt))S(this,k,gi).call(this,x,y);l(this,jt).clear()}if(g)for(let x of this.current.keys())xo.add(x);this.activate();for(var r=un=[],n=[],o=wo=[],i=Ka+1;l(this,Qe).length>0;){Wa++>1e3&&(S(this,k,go).call(this),Hl());var s=++Ka,a=S(this,k,Qa).call(this,s);vs.push(a),wi.push(s);try{for(let x=0;x<a.length;x++){var f=a[x];(f.f&16384)===0&&S(this,k,tf).call(this,f,r,n,s)}}catch(x){let y=S(this,k,ms).call(this);if(y)S(this,k,zt).call(this,n),S(this,k,zt).call(this,r),S(this,k,zt).call(this,l(this,Qe)),S(this,k,zt).call(this,o);else{for(let M of l(this,Qe))ue(M,1024);for(let M of o)ue(M,1024)}Y(this,Qe,[]);for(let M of a)Es(M,0);throw y||this.discard(),x}finally{vs.pop(),wi.pop()}if(l(this,Qe).length>0){for(let x of n)l(this,Qe).push(x);for(let x of r)l(this,Qe).push(x);n.length=0,r.length=0}}if(R=null,o.length>0){var c=xi.ensure();for(let x of o)(x.f&1024)===0&&c.schedule(x,4096)}if(un=null,wo=null,this.merge_requests.size>0){let x=Array.from(this.merge_requests,Xe).filter(y=>y!==this&&y.linked&&!y.is_fork).sort((y,M)=>y.id-M.id);if(this.merge_requests.clear(),x.length>0){S(this,k,zt).call(this,n),S(this,k,zt).call(this,r);for(var m=this,_=x.length;_--;){var d=x[_];d!==m&&(S(b=d,k,xs).call(b,m),m=d)}return m}}if(S(this,k,ms).call(this)){S(this,k,zt).call(this,n),S(this,k,zt).call(this,r);for(let x of l(this,gr))Es(x,i);return o.length>0?R:null}let p=S(this,k,rf).call(this);if(p)return S(this,k,zt).call(this,n),S(this,k,zt).call(this,r),S(T=p,k,xs).call(T,this),p;if(D&&Yr.size>0)for(let x of Yr)x.is_ready(this)&&(x.reveal(),x.queue_effects(r));S(this,k,bs).call(this,!0),S(this,k,ys).call(this,l(this,bo));var w=mi,E=fn;try{mi=!0;var u=Za(n);j&&Xa!==null&&Xa(),Za(r,u)}finally{mi=w,fn=E}l(this,Fn)?.resolve();var h=R;if(l(this,Je).size===0&&(l(this,Qe).length===0||h!==null)&&S(this,k,go).call(this),D&&this.commit_writes(),h!==null&&ce!==null)for(let[x,y]of ce.reverted_values)h.previous.get(x)?.wv!==y.wv&&ce.reverted_values.delete(x);return h},gs=function(t){if(D){var r=new Set(t),n=new Set;for(let a of r){var o=a.reactions;if(o!==null)for(let f of o){var i=f.f;if((i&2)!==0){(i&1024)!==0&&ue(f,4096),r.add(f);continue}var s=f;n.has(s)||(n.add(s),(i&155648)===0&&!this.is_skipped(s)&&this.schedule(s,4096))}}}},tf=function(t,r,n,o){t.wv=o-1;for(var i=t.first;i!==null;){var s=i.f,a=(s&96)!==0,f=a&&i.wv<o,c=f||(s&139264)!==0||S(this,k,Ln).call(this,i);if(!c&&i.fn!==null){a?(s&64)!==0&&(i.wv=o-1):(s&4)!==0?r.push(i):D&&(s&16777224)!==0?n.push(i):Pr(i)&&or(i);var m=i.first;if(m!==null){i=m;continue}}for(;i!==null;){var _=i.next;if(_!==null){i=_;break}i=i.parent}}},rf=function(){for(var t=this.prev;t!==null;t=t.prev)if(!t.is_fork&&S(this,k,ws).call(this,t))return t;return null},ws=function(t){for(let r of this.current.keys())if(t.current.has(r))return!0;return!1},xs=function(t){var o;g&&lo(l(t,Qe).length===0,"Batch has scheduled effects");for(let i of t.merge_requests)this.merge_requests.add(i);t.merge_requests.clear();for(let[i,s]of t.current){if(!this.previous.has(i)){let a=t.previous.get(i);a&&this.previous.set(i,a)}this.current.set(i,s)}for(let[i,s]of t.async_deriveds){let a=this.async_deriveds.get(i);a&&a!==s&&s.promise.then(a.resolve,a.reject),this.async_deriveds.set(i,s)}for(let[i,s]of t.records??[])if((i.f&16)===0){var r=this.records?.get(i);(this.records??(this.records=new Map)).set(i,s),t.records?.delete(i),To(i,r)}if(t.async_deriveds.clear(),l(t,Je).size>0){for(let[i,s]of l(t,Je))l(this,Je).set(i,(l(this,Je).get(i)??0)+s);l(t,Je).clear()}if(l(t,Gt).length>0){for(let i of l(t,Gt))l(this,Gt).push(i);l(t,Gt).length=0}if(l(t,jt).size>0){for(let[i,s]of l(t,jt))S(this,k,hi).call(this,i,s);l(t,jt).clear()}let n=()=>t.discard();this.oncommit(n),this.ondiscard(n),t.merged=this,S(o=t,k,go).call(o)},hi=function(t,r){(r===2048||l(this,jt).get(t)!==2048)&&l(this,jt).set(t,r)},zt=function(t){for(var r=0;r<t.length;r+=1){var n=t[r],o=n.f&6144;o!==0&&(S(this,k,hi).call(this,n,n.dv===null?4096:o),ue(n,1024))}},nf=function(){var i;if(D){for(let s=Fe;s!==null;s=s.next)if(s!==this){var t=s.id<this.id,r=[];for(let[a,f]of this.current){var n=s.current.get(a);if(n!==void 0)if(t&&f.v!==n.v&&!n.async)s.current.set(a,f);else continue;r.push(a)}if(!(!s.started||s.current.size===0)){var o=!0;for(let a of s.current.keys())if(!this.current.has(a)){o=!1;break}o&&t?s.discard():r.length>0&&(g&&lo(l(s,Qe).length===0,"Batch has scheduled effects"),S(i=s,k,gs).call(i,r),pi.add(s))}}this.current.clear(),this.previous.clear()}},ys=function(t){t===null||t.size===0||(ie(()=>{for(let[n,o]of t){if(o===null){n(this);continue}var r=yo();for(let[i,s]of o)r.reverted_values.has(i)&&r.reverted_values.set(i,s);try{n(this)}finally{ce=r.parent}}}),t.clear())},gi=function(t,r){(t.f&2048)===0&&ue(t,r),l(this,Qe).push(t)},bs=function(t=!1){var r=this.records;if(r!==null){this.records=null;for(let[o,i]of r){if((o.f&16386)===0){var n=(o.f&4194304)!==0&&yi(i)&&!yi(o);if(t&&!n&&(_i(o,i),(o.f&4194304)!==0))for(let s=Fe;s!==null;s=s.next)s!==this&&!s.records?.has(o)&&s.async_deriveds.get(o)?.reject(Ut);ff(o)}To(o,i)}}},of=function(){if(D){var t=this.prev,r=Fe;t.next=this.next,this.next===null?sn=t:this.next.prev=t,this.prev=null,this.next=r,r.prev=Fe=this,this.id=r.id-1}},go=function(){if(this.linked){var t=this.prev,r=this.next;t===null?Fe=r:t.next=r,r===null?sn=t:r.prev=t,this.linked=!1,S(this,k,bs).call(this)}};var et=xi,Xa=null;function Vl(){for(var e=C??A;e!==null&&(e.f&64)!==0;)e=e.parent;return e!==null&&(e.f&4)===0||un!==null||fi!==null||R?.is_fork||_t}function Bn(e){return(g||D)&&Vl()&&(g&&xa(),D)?e?.():sf(e)}function sf(e){var t=nn,r=se!==R?se:null;nn=!0;try{var n;for(e&&(sf(),n=e());;){if(Pa(),R===null)return n;R.flush()}}finally{nn=t,se=r}}function Hl(){if(g){var e=new Map;for(let r of R.current.keys())for(let[n,o]of r.updated??[]){var t=e.get(n);t||(t={error:o.error,count:0},e.set(n,t)),t.count+=o.count}for(let r of e.values())r.error&&console.error(r.error)}try{Aa()}catch(r){g&&xe(r,"stack",{value:""}),st(r,ps)}}var mi=!1,fn=null,hr=null,xr=null;function ql(e){if((e.f&32772)!==4)return!1;for(var t=e.b;t!==null;t=t.parent)if(t.is_pending)return t.defer_effect(e),!0;return!1}function Za(e,t=null){var r=e.length;if(r===0)return t;for(var n=0;n<r;){var o=e[n++];if((o.f&24576)===0&&!R?.is_skipped(o)&&!ql(o)&&Pr(o)){hr=new Set;var i=Pn;if(or(o),o.edges===null&&o.first===null&&o.nodes===null&&o.teardown===null&&o.ac===null&&$i(o),hr?.size>0){var s=ce;t!==null&&yo(t);var a=xr;xr=new Map(t);try{for(let c of hr){if((c.f&24576)!==0||R?.is_skipped(c))continue;let m=[c],_=c.parent;for(;_!==null;)hr.has(_)&&(hr.delete(_),m.push(_)),_=_.parent;for(let d=m.length-1;d>=0;d--){let p=m[d];(p.f&24576)!==0||R?.is_skipped(p)||or(p)}}}finally{xr=a,hr?.clear(),ce=s}}if(Pn!==i&&R!==null&&fn!==null)for(let c of fn){var f=R.current.get(c);f!==void 0&&f.wv>i&&(t??(t=new Map)).set(c,f)}}fn?.clear()}return hr=null,t}function Ul(e,t){for(var r=e.next;r!==null&&(r.is_fork||!r.current.has(t));)r=r.next;return r}function zl(e,t){So(),e.v=t.v,e.wv=t.wv,e.f=t.e?e.f|8388608:e.f&-8388609,(e.f&2)!==0&&(e.f|=67108864,Lr(e))}var Yn=!1;function af(e){var t=F,r=ct,n=se;F=ct=se=null;try{return e()}finally{F=t,ct=r,se=n}}function Es(e,t){if(!(t!==0&&(e.f&32)!==0&&e.wv<t)){ue(e,1024);for(var r=e.first;r!==null;)Es(r,t),r=r.next}}var Ao=null;function Ct(e,t){return e.label=t,Ti(e.v,t),e}function Ti(e,t){var r;try{r=e?.[Ko]}catch{return e}return r?.call(e,t),e}var mr=new Set;function us(e){mr=e}var Ei=0;function lf(){Ei++}function uf(){--Ei===0&&mr.size>0&&Ss()}function ht(e,t){var r={f:0,v:e,reactions:null,equals:ti,rv:0,wv:0};return g&&Pt&&(r.created=t??Bt("created at"),r.updated=null,r.set_during_effect=!1,r.trace=null),r}function Hr(e,t){let r=ht(e,t);return ui(r),r}function qr(e,t=!1,r=!0){var o;let n=ht(e);return t||(n.equals=ri),Ir&&r&&W!==null&&W.l!==null&&((o=W.l).s??(o.s=[])).push(n),n}function No(e){C!==null&&(!vt||(C.f&131072)!==0)&&Ht()&&(C.f&4325394)!==0&&(Ot===null||!Ot.has(e))&&Ma()}function br(e,t,r=!1){return No(e),Er(e,t,r)}function Er(e,t,r=!1){let n=r?ir(t):t;return g&&Ti(n,e.label),Ur(e,n,wo)}function Ur(e,t,r=null){var n=e.equals(t)&&(e.f&8388608)===0,o=F?.get(e);if(!n||o!==void 0&&(o.e||!e.equals.call(o,t))){var i=et.ensure();if((e.f&67110914)===2050&&On(e),i.capture(e,t,n,!1,r),g){if(Pt||A!==null){e.updated??(e.updated=new Map),xo.add(e);let s=(e.updated.get("")?.count??0)+1;if(e.updated.set("",{error:null,count:s}),Pt||s>5){let a=Bt("updated at");if(a!==null){let f=e.updated.get(a.stack);f||(f={error:a,count:0},e.updated.set(a.stack,f)),f.count++}}}A!==null&&(e.set_during_effect=!0)}Ht()&&A!==null&&(A.f&1024)!==0&&(A.f&96)===0&&(Et===null?cf([e]):Et.push(e))}else _t&&Ts(e);return t}function Ss(){af(Wl)}function Wl(){for(let e of mr){(e.f&1024)!==0&&ue(e,4096);let t;try{t=Pr(e)}catch{t=!0}t&&or(e)}mr.clear()}function Ns(e){Er(e,e.v+1)}var Kl=/^[a-zA-Z_$][a-zA-Z_$0-9]*$/;function Rs(e){return(F?.get(e)??e).v}function _f(e){var t=_t&&!Yn&&e.wv<=Hn?ce?.reverted_values.get(e):void 0;return(t??F?.get(e)??e).v}function ir(e){if(typeof e!="object"||e===null||We in e||Wo in e)return e;let t=Qr(e);if(t!==Xi&&t!==va)return e;var r=new Map,n=_r(e),o=Hr(0),i=g&&Pt?Bt("created at"):null,s=zr,a=d=>{if(zr===s)return d();var p=C,w=zr;ke(null),Cs(s);var E=d();return ke(p),Cs(w),E};n&&(r.set("length",Hr(e.length,i)),g&&(e=Zl(e)));var f="";let c=!1;function m(d){if(!c){c=!0,f=d,Ct(o,"".concat(f," version"));for(let[p,w]of r)Ct(w,Ro(f,p));c=!1}}var _=(d,p)=>a(()=>{var w=p?.writable?p.value:oe,E=Hr(w,i);try{E.v=ir(w)}catch{}return g&&Ct(E,Ro(f,d)),E});return new Proxy(e,{defineProperty(d,p,w){(!("value"in w)||w.configurable===!1||w.enumerable===!1||w.writable===!1)&&Oa(),No(o);var E=r.get(p);return E===void 0?a(()=>{var u=Hr(w.value,i);return r.set(p,u),g&&typeof p=="string"&&Ct(u,Ro(f,p)),u}):Er(E,w.value,!0),!0},deleteProperty(d,p){No(o);var w=r.get(p);return w===void 0&&p in d&&(w=_(p,Ge(d,p)),r.set(p,w)),w!==void 0&&(Er(w,oe),Ns(o)),!0},get(d,p,w){if(p===We)return e;if(g&&p===Ko)return m;var E=r.get(p),u=p in d;if(E===void 0&&(!u||Ge(d,p)?.writable)&&(E=a(()=>{var b=ir(u?d[p]:oe),T=Hr(b,i);return g&&Ct(T,Ro(f,p)),T}),r.set(p,E)),E!==void 0){var h=v(E);return h===oe?void 0:h}return Reflect.get(d,p,w)},getOwnPropertyDescriptor(d,p){this.has?.(d,p);var w=Reflect.getOwnPropertyDescriptor(d,p),E=r.get(p);if(E!==void 0){var u=v(E);if(u===oe)return;if(w&&"value"in w)w.value=u;else return{enumerable:!0,configurable:!0,value:u,writable:!0}}return w},has(d,p){if(p===We)return!0;var w=r.get(p),E=w===void 0&&Reflect.has(d,p);if(w!==void 0||(A!==null||C!==null)&&(!E||Ge(d,p)?.writable)){w===void 0&&(w=a(()=>{var h=E?ir(d[p]):oe,b=Hr(h,i);return g&&Ct(b,Ro(f,p)),b}),r.set(p,w));var u=v(w);return u!==oe}return E},set(d,p,w,E){No(o);var u=r.get(p),h=p in d;if(n&&p==="length")for(var b=w;b<Rs(u);b+=1){var T=r.get(b+"");T===void 0&&b in d&&(T=_(b+"",Ge(d,b)),r.set(b+"",T)),T!==void 0&&Er(T,oe)}var x=Ge(d,p);if(u===void 0)(!h||x?.writable)&&(u=_(p,x),Er(u,ir(w)),r.set(p,u));else{h=Rs(u)!==oe;var y=a(()=>ir(w));Er(u,y)}if(x?.set&&x.set.call(E,w),!h){if(n&&typeof p=="string"){var M=r.get("length"),te=Number(p);Number.isInteger(te)&&te>=Rs(M)&&Er(M,te+1)}Ns(o)}return!0},ownKeys(d){v(o);var p=Reflect.ownKeys(d).filter(u=>{var h=r.get(u);return h===void 0||_f(h)!==oe});for(var[w,E]of r)_f(E)!==oe&&!(w in d)&&p.push(w);return p},setPrototypeOf(){Da()}})}function Ro(e,t){return typeof t=="symbol"?"".concat(e,"[Symbol(").concat(t.description??"",")]"):Kl.test(t)?"".concat(e,".").concat(t):/^\d+$/.test(t)?"".concat(e,"[").concat(t,"]"):"".concat(e,"['").concat(t,"']")}function Si(e){try{if(e!==null&&typeof e=="object"&&We in e)return e[We]}catch{}return e}var Xl=new Set(["copyWithin","fill","pop","push","reverse","shift","sort","splice","unshift"]);function Zl(e){return new Proxy(e,{get(t,r,n){var o=Reflect.get(t,r,n);return Xl.has(r)?function(...i){lf();try{return o.apply(this,i)}finally{uf()}}:o}})}function df(){let e=Array.prototype,t=Array.__svelte_cleanup;t&&t();let{indexOf:r,lastIndexOf:n,includes:o}=e;e.indexOf=function(i,s){let a=r.call(this,i,s);if(a===-1){for(let f=s??0;f<this.length;f+=1)if(Si(this[f])===i){Qo("array.indexOf(...)");break}}return a},e.lastIndexOf=function(i,s){let a=n.call(this,i,s??this.length-1);if(a===-1){for(let f=0;f<=(s??this.length-1);f+=1)if(Si(this[f])===i){Qo("array.lastIndexOf(...)");break}}return a},e.includes=function(i,s){let a=o.call(this,i,s);if(!a){for(let f=0;f<this.length;f+=1)if(Si(this[f])===i){Qo("array.includes(...)");break}}return a},Array.__svelte_cleanup=()=>{e.indexOf=r,e.lastIndexOf=n,e.includes=o}}var Os,pf,Ds,vf=os,mf=os;function hf(){if(Os===void 0){Os=window,pf=document;var e=Element.prototype,t=Node.prototype,r=Text.prototype;vf=Ge(t,"firstChild").get,mf=Ge(t,"nextSibling").get,Zi(e)&&(e[oo]=void 0,e[Qi]=null,e[es]=void 0,e.__e=void 0),Zi(r)&&(r[io]=void 0),g&&(Ds=/Firefox/.test(navigator.userAgent),xe(e,"__svelte_meta",{value:null,enumerable:!1,writable:!0,configurable:!0}),df())}}function Ms(e){return $?$.createText(e):document.createTextNode(e)}function qn(){return $?$.createText(""):document.createTextNode("")}function tt(){return $?$.createComment(""):document.createTextNode("")}function Pe(e){return $?$.getFirstChild(e):vf.call(e)}function $e(e){return $?$.getNextSibling(e):mf.call(e)}function z(e,t){if(!N)return Pe(e);var r=Pe(O);if(r===null)r=ae(O,qn());else if(t&&ye(r)!==Or){var n=qn();return Ue(r,n),X(n),n}return t&&Mo(r),X(r),r}function sr(e,t=!1){if(!N){var r=Pe(e);return Jl(r)&&it(r)===""?$e(r):r}if(t){if(ye(O)!==Or){var n=qn();return O&&Ue(O,n),X(n),n}Mo(O)}return O}function Z(e,t=!1){if(!N)return Pe(e);var r=z(e,t);return H(e),r}function I(e,t=1,r=!1){let n=N?O:e;for(var o;t--;)o=n,n=$e(n);if(!N)return n;if(r){if(ye(n)!==Or){var i=qn();return n===null?o&&Ql(o,i):Ue(n,i),X(i),i}Mo(n)}return X(n),n}function Co(e){if($){for(var t=$.getFirstChild(e);t!==null;){var r=$.getNextSibling(t);$.remove(t),t=r}return}e.textContent=""}function Oo(){if(!D&&xr===null)return!1;var e=A.f;return(e&32768)!==0}function ar(e,t,r){return $?$.createElement(e):t==null||t===Zo?r?document.createElement(e,{is:r}):document.createElement(e):r?document.createElementNS(t,e,{is:r}):document.createElementNS(t,e)}function Dt(){return $?$.createFragment():document.createDocumentFragment()}function Do(e=""){return $?$.createComment(e):document.createComment(e)}function cn(e,t,r=""){if($){$.setAttribute(e,t,r);return}if(t.startsWith("xlink:")){e.setAttributeNS("http://www.w3.org/1999/xlink",t,r);return}return e.setAttribute(t,r)}function Mo(e){if($||e.nodeValue.length<65536)return;let t=e.nextSibling;for(;t!==null&&ye(t)===Or;)t.remove(),e.nodeValue+=t.nodeValue,t=e.nextSibling}function Jl(e){return $?!!e&&ye(e)===ot:e instanceof Comment}function ye(e){if(e!=null){if($){let t=$.getNodeType(e);return ma[t]}return e.nodeType}}function ki(e){return $?"":e.nodeName}function _n(e){return $?$.getLastChild(e):e.lastChild}function Un(e){return $?$.getParent(e):e.parentNode}function ae(e,t){return $?($.insert(e,t,null),t):e.appendChild(t)}function Ue(e,t){if($){var r=$.getParent(e);$.insert(r,t,e);return}e.before(t)}function Ql(e,t){if($){var r=$.getParent(e),n=$.getNextSibling(e);$.insert(r,t,n);return}e.after(t)}function pr(e){if($){$.remove(e);return}e.remove()}function Is(e,t){return $?($.remove(t),t):e.removeChild(t)}function gf(e,t){if($){$.setText(e,t);return}e.nodeValue=t}function it(e){return $?$.getText(e):e.nodeValue}function Io(e,t){return $?$.getAttribute(e,t):e.getAttribute(t)}function dn(e,t){if($){$.removeAttribute(e,t);return}e.removeAttribute(t)}function wf(e,t){return $&&Ta("importNode"),document.importNode(e,t)}function xf(e,t,r){e.classList.toggle(t,r)}var Ls=new WeakMap;function yf(e){var t=A;if(t===null)return e;if(g&&e instanceof Error&&!Ls.has(e)&&Ls.set(e,eu(e,t)),(t.f&32768)===0&&(t.f&4)===0)throw g&&!t.parent&&e instanceof Error&&bf(e),e;st(e,t)}function st(e,t){if(e===xt)throw e;if(!(t!==null&&(t.f&16384)!==0)){for(;t!==null;){if((t.f&128)!==0&&(t.f&33570816)===0){if((t.f&32768)===0)throw e;try{t.b.error(e);return}catch(r){e=r}}t=t.parent}throw g&&e instanceof Error&&bf(e),e}}function eu(e,t){let r=Ge(e,"message");if(!(r&&!r.configurable)){for(var n=Ds?"  ":"	",o="\n".concat(n,"in ").concat(t.fn?.name||"<unknown>"),i=t.ctx;i!==null;)o+="\n".concat(n,"in ").concat(i.function?.[Rt].split("/").pop()),i=i.p;return{message:e.message+"\n".concat(o,"\n"),stack:e.stack?.split("\n").filter(s=>!s.includes("svelte/src/internal")).join("\n")}}}function bf(e){let t=Ls.get(e);t&&(xe(e,"message",{value:t.message}),xe(e,"stack",{value:t.stack}))}function tu(e,t){var r=t.last;r===null?t.last=t.first=e:(r.next=e,e.prev=r,t.last=e)}function fr(e,t){var r=A;if(g)for(;r!==null&&(r.f&131072)!==0;)r=r.parent;r!==null&&(r.f&8192)!==0&&(e|=8192);var n={ctx:W,deps:null,dv:null,edges:null,nodes:null,f:e|2048|512,first:null,fn:t,last:null,next:null,parent:r,b:r&&r.b,prev:null,teardown:null,wv:0,ac:null,r:$};g&&(n.component_function=Vt);var o=n;if((e&4)!==0)un!==null?un.push(n):et.ensure().schedule(n,2048);else if(t!==null){try{or(n)}catch(s){throw we(n),s}o.edges===null&&o.teardown===null&&o.nodes===null&&o.first===o.last&&(o.f&524288)===0&&(o=o.first,(e&16)!==0&&(e&65536)!==0&&o!==null&&(o.f|=65536))}if(o!==null&&(o.parent=r,r!==null&&tu(o,r),C!==null&&(C.f&2)!==0&&(e&64)===0)){var i=C;(i.effects??(i.effects=[])).push(o)}return n}function Vn(){return C!==null&&!vt}function Le(e){let t=fr(8,null);return ue(t,1024),t.teardown=e,t}function Ya(e){return fr(4,e)}var $s=!1;function Ai(e){et.ensure();let t=fr(524352,e);return()=>{we(t)}}function $f(e){et.ensure();let t=fr(524352,e);return(r={})=>new Promise(n=>{r.outro?$r(t,()=>{we(t),n(void 0)}):(we(t),n(void 0))})}function Mt(e){return fr(4,e)}function fs(e){return fr(4718592,e)}function rt(e,t=0){return fr(8|t,e)}function Ce(e,t=[],r=[],n=[]){ai(n,t,r,o=>{fr(8,()=>{e(...o.map(v))})})}function ft(e,t=0){var r=fr(16|t,e);return g&&(r.dev_stack=Yt),r}function me(e){return fr(524320,e)}function Bs(e){var t=e.teardown;if(t!==null){e.teardown=null;let r=_t,n=Hn,o=ce,i=C;Fs(!0),ke(null);try{t.call(null)}catch(s){st(s,e.parent)}finally{Fs(r,n),bi(o),ke(i)}}}function vo(e,t=!1){var r=e.first;for(e.first=e.last=null;r!==null;){mo(r);var n=r.next;(r.f&64)!==0?Sf(r):we(r,t),r=n}}function Tf(e){for(var t=e.first;t!==null;){var r=t.next;(t.f&64)!==0?($i(t),Sf(t)):(t.f&32)===0&&we(t),t=r}}function Sf(e){e.parent=e.prev=e.next=null,Ja(e)}function we(e,t=!0){var r=!1,n=j?De(e.r):null;try{(t||(e.f&262144)!==0)&&e.nodes!==null&&e.nodes.end!==null&&(kf(e.nodes.start,e.nodes.end),r=!0),e.f|=33554432,vo(e,t&&!r),ho(e);var o=e.nodes&&e.nodes.t;if(o!==null)for(let s of o)s.stop();Bs(e)}finally{j&&Me(n)}e.f^=33554432,e.f|=16384;var i=e.parent;i!==null&&i.first!==null&&$i(e),g&&(e.component_function=null),e.next=e.prev=e.teardown=e.ctx=e.deps=e.dv=e.edges=e.fn=e.nodes=e.ac=e.b=e.r=null}function kf(e,t){for(;e!==null;){var r=e===t?null:$e(e);pr(e),e=r}}function $i(e){var t=e.parent,r=e.prev,n=e.next;r!==null&&(r.next=n),n!==null&&(n.prev=r),t!==null&&(t.first===e&&(t.first=n),t.last===e&&(t.last=r))}function $r(e,t,r=!0){var n=[];e.f|=256,Af(e,n,!0);var o=()=>{r&&we(e),t&&t()},i=n.length;if(i>0){var s=ce,a=()=>{if(!--i){var c=ce;try{s&&(s.derived_cache.clear(),bi(s)),o()}finally{s&&bi(c)}}};for(var f of n)f.out(a)}else o()}function Af(e,t,r){if((e.f&8192)===0){e.f^=8192;var n=e.nodes&&e.nodes.t;if(n!==null)for(let a of n)(a.is_global||r)&&t.push(a);for(var o=e.first;o!==null;){var i=o.next;if((o.f&64)===0){var s=(o.f&65536)!==0||(o.f&32)!==0&&(e.f&16)!==0;Af(o,t,s?r:!1)}o=i}}}function zn(e){e.f&=-257,Nf(e,!0)}function Nf(e,t){if((e.f&256)===0&&(e.f&8192)!==0){e.f^=8192;var r=D&&(e.f&128)!==0&&e.b?.is_pending;((e.f&1024)===0||r)&&et.ensure().schedule(e,4096);for(var n=e.first;n!==null;){var o=n.next,i=(n.f&65536)!==0||(n.f&32)!==0;Nf(n,i?t:!1),n=o}var s=e.nodes&&e.nodes.t;if(s!==null)for(let a of s)(a.is_global||t)&&a.in()}}function Gn(e,t){if(e.nodes){var r=j?De(e.r):null;try{for(var n=e.nodes.start,o=e.nodes.end;n!==null;){var i=n===o?null:$e(n);ae(t,n),n=i}}finally{j&&Me(r)}}}var Rf=null;function jn(e){var t=C,r=A;ke(null),Re(null);try{return e()}finally{ke(t),Re(r)}}var _t=!1,Hn=0;function Fs(e,t=Pn){_t=e,Hn=t}var Df={v:void 0,wv:0,e:!1,assigned:!1},C=null,vt=!1;function ke(e){C=e}var A=null;function Re(e){A=e}var Ot=null;function ui(e){C!==null&&(!D&&(C.f&2097152)!==0||(C.f&2)!==0)&&(Ot??(Ot=new Set)).add(e)}var fe=null,dt=0,vn=null,Et=null;function cf(e){Et=e}var Pn=1,pn=0,zr=pn;function Cs(e){zr=e}var lr=0,lt=null,In=0;function So(){lr!==0&&(lt?.clear(),In++)}function ou(){lr=0,lt=null}function Ga(e){if(lt!==null){var t=lt.get(e);if(t&&t.entry.wv===t.wv)return t.entry}}function ja(e,t,r){lt!==null&&r===In&&lt.set(e,{entry:t,wv:t.wv})}function ko(e=!1){return e||So(),++Pn}function ks(e){return F===null?(Dn(e),e.wv):(e.f&2)!==0?Mn(e).wv:(F.get(e)??e).wv}function po(e,t){if(e!==null){lr!==0&&F!==null&&(lr+=t.length,lr>1e5&&(lt??(lt=new Map)));for(var r=0;r<t.length;r++)if(ks(e[r])!==t[r])return!1}return!0}function ci(e,t,r=null){if(e!==null)for(var n=0;n<e.length;n++){var o=e[n];if((o.f&2)===0){if(ks(o)>t)return!0;continue}var i=o;if(F===null?Dn(o):i=Mn(o),i.wv>t){var s=i===o?(o.f&67108864)!==0:!("dv"in i);if(s)return!0;if(r===null)r=new Set;else if(r.has(i))continue;if(ci(i.deps,t,r))return!0;r.add(i)}}return!1}function As(e){return(e.f&4194320)!==0&&se?.get_record(e)||e}function Pr(e){var t=e.f;if((t&6144)===0)return!1;if((t&67108864)!==0){if(ci(e.deps,e.wv))return!0}else{if((t&2048)!==0)return!0;var r=As(e),n=r.deps,o=r.dv;if(o===null)return!0;if(F===null){var i=lr!==0,s=In;if(i&&(lr+=o.length,lr>1e5&&(lt??(lt=new Map),(t&512)===0&&lt.get(e)===null)))return!1;for(var a=0,f=o.length;a<f;a++){var c=n[a];if(Dn(c),c.wv!==o[a])return!0}i&&(t&514)===2&&s===In&&lt?.set(e,null)}else if(!po(n,o))return!0}return(t&512)!==0&&ue(e,1024),!1}function Mf(e,t,r){var n=e.reactions;if(n!==null&&!(!D&&Ot!==null&&Ot.has(e)))for(var o=r===void 0?2048:4096,i=0;i<n.length;i++){var s=n[i];if((s.f&2)!==0){var a=s;if(r??(r=new Set),r.has(a))continue;r.add(a),Mf(a,t,r)}else t===s&&et.ensure().schedule(t,o)}}var pt=null,Wt=!1;function Gr(e){Wt&&e&&jn(()=>e.abort($n))}function To(e,t,r=!1){if(!(!Wt||!t?.ac)){for(var n=Fe;n!==null;n=n.next)if(n.records?.get(e)===t&&!(r&&(n===se||Ys(R,n))))return;Gr(t.ac),t.ac=null}}function iu(e,t){var r=R,n=(t&2)!==0;if(!(n&&_t&&!Yn)){var o=r===null||!r.is_fork;To(e,se?.records?.get(e),!0),(n?F===null||o&&yi(e):o)&&Gr(e.ac);for(var i=Fe;i!==null;i=i.next)Ys(r,i)&&To(e,i.records?.get(e),!0)}}function If(e){Gr(e.ac),e.ac=pt}function yi({deps:e,dv:t}){return t===null||t.some((r,n)=>e[n].wv!==r)}function Ys(e,t){return e!==null&&!e.is_fork&&!t.is_fork&&t.id<e.id&&(F===null||t.previous.size===0||e.folded.includes(t))}function mo(e){if(!Wt||(e.f&134217728)===0)return!1;e.f^=134217728,Gr(e.ac),e.ac=null;for(var t=Fe;t!==null;t=t.next){var r=t.records?.get(e);r?.ac&&(Gr(r.ac),r.ac=null)}return!0}function su(e){return(e&4194304)===0&&(e&32784)!==32784?!1:se!==null&&se===R}function _s(e){let t=R;var r=fe,n=dt,o=vn,i=Et,s=C,a=Ot,f=W,c=vt,m=zr,_=e.f;fe=null,dt=0,vn=null,Et=null,C=(_&96)===0?e:null,Ot=null,vr(e.ctx),vt=!1,zr=++pn;var d=pt;pt=null,Wt&&(_&134217728)!==0&&iu(e,_);try{e.f|=2097152;var p=e.fn,w=p();if(e.f|=32768,Of(e,_,w,!1),Ht()&&Et!==null&&!vt&&(fe!==null||dt>0)&&(e.f&6146)===0)for(var E=0;E<Et.length;E++)Mf(Et[E],e);if(s!==null&&s!==e){if(pn++,s.deps!==null)for(let b=0;b<n;b+=1)s.deps[b].rv=pn;if(r!==null)for(let b of r)b.rv=pn;Et!==null&&(i===null?i=Et:i.push(...Et))}return w}catch(b){var u=b;try{u=yf(b)}finally{Of(e,_,u,u===b)}return u}finally{var h=pt?.signal;Wt&&t!==null&&h!==void 0&&h.addEventListener("abort",()=>{if(R!==null){let b=Xe(t);b!==R&&b.linked&&!b.is_fork&&R.merge_requests.add(b)}}),e.f^=2097152,fe=r,dt=n,vn=o,Et=i,C=s,Ot=a,vr(f),vt=c,zr=m,pt=d}}function Of(e,t,r,n){var o=e.deps,i=dt+(fe===null?0:fe.length),s=e.dv;if((e.f&16384)!==0){Gr(pt);return}if(Wt&&pt!==null&&(e.f&134217728)===0&&(Gr(pt),pt=null),(t&2)!==0&&_t&&!Yn){for(var a=0,f=0;f<i;f++){var c=f<dt?o[f]:fe[f-dt];a=Math.max(a,Hf(c))}Df={v:r,wv:a,e:n,assigned:(t&67108864)!==0};return}if((t&2)!==0&&F===null&&Fe!==null&&Fe.next!==null&&Ff(e,t),fe===null&&F===null&&s!==null&&i===o?.length&&e.edges===o&&(t&4194320)===0){for(var m=0;m<i;m++)s[m]=o[m].wv;s.length!==i&&(s.length=i),(t&2)!==0&&Lf(e,r,n),Wt&&(e.ac||pt)&&If(e);return}au(e,t,i,r,n)}function Lf(e,t,r){var n=e.f&-67108865;(r||(n&8388608)!==0||!e.equals(t))&&(e.v=t,e.wv=ko(!0),n=r?n|8388608:n&-8388609),e.f=n,Lr(e)}function au(e,t,r,n,o){var i=su(t);if(F!==null&&(t&2)!==0){var s=F.get(e);s!==void 0&&s.wv!==e.wv&&(i=!0)}var a=e.deps,f=a;(fe!==null||dt!==a?.length)&&(f=dt===0?fe:a.slice(0,dt).concat(fe??[]));for(var c=!i&&F===null&&e.dv!==null?e.dv:[],m=0;m<r;m++){var _=f[m];c[m]=fu(_),F!==null&&(t&2)!==0&&(c[m]!==_.wv||(_.f&1026)===2)&&(i=!0)}c.length!==r&&(c.length=r),!i&&F!==null&&(t&2)!==0&&Ff(e,t);var d=i||Pf(e),p=Vn()&&(e.f&512)!==0,w=e.edges;if(i&&w!==null){if(fe!==null){e.edges=w=w.slice();for(_ of fe)dr.call(w,_)||(w.push(_),p&&(_.reactions??(_.reactions=[])).push(e))}}else if(!d&&w===a){if(w!==null)for(m=dt;m<w.length;m++)Ni(e,w[m]);if(p&&fe!==null)for(_ of fe)(_.reactions??(_.reactions=[])).push(e);e.edges=f}else{var E=new Set(f);if(d)for(var u=Fe;u!==null;u=u.next)for(_ of u.records?.get(e)?.deps??[])E.add(_);var h=d?Array.from(E):f;for(_ of w??[])E.delete(_)||Ni(e,_);if(p)for(_ of E)(_.reactions??(_.reactions=[])).push(e);e.edges=h}if(i){var b=se;(b.records??(b.records=new Map)).set(e,(t&2)!==0?{deps:f,dv:c,v:n,e:o,wv:lu(e,b,n,o),ac:pt}:{deps:f,dv:c,ac:pt})}else e.deps=f,e.dv=c,Wt&&(e.ac||pt)&&If(e),(t&2)!==0&&(Lf(e,n,o),se?.records?.delete(e))}function Ff(e,t){var r=e.dv;if(!(r===null||r.length===0||(t&67108864)!==0)){for(var n,o=Wt?e.ac:null,i=o!==null&&R!==null&&R.is_fork&&!o.signal.aborted,s=Fe;s!==null;s=s.next)s!==se&&!s.records?.has(e)&&(o===null||i||Ys(R,s))&&(n??(n={deps:e.deps,dv:r.slice(),v:e.v,wv:e.wv,e:(t&8388608)!==0}),(s.records??(s.records=new Map)).set(e,n));i&&n!==void 0&&(n.ac=o,e.ac=null)}}function fu(e){if(F===null)return e.wv;if((e.f&2)!==0){var t=ct,r=t.get(e);return r!==void 0?r.wv:vn?.get(e)??-1}return(F.get(e)??e).wv}function lu(e,t,r,n){if(!n){var o=t.get_record(e);if(o!==void 0&&!o.e&&e.equals.call(o,r))return o.wv;if((e.f&8388608)===0&&e.equals(r))return e.wv}return ko(!0)}function _i(e,t){if(e.deps=t.deps,e.dv=(e.f&2)!==0?t.dv.slice():t.dv,(e.f&2)!==0){var r=e;r.v=t.v,r.wv=t.wv,r.f=(t.e?r.f|8388608:r.f&-8388609)&-67108865,Lr(r)}Wt&&Gr(e.ac),e.ac=t.ac??null,t.ac=null}function Pf(e){for(var t=Fe;t!==null;t=t.next)if(t.records?.has(e))return!0;return!1}function ff(e){var t=e.edges,r=e.deps;if(!(t===r||Pf(e))){for(var n of t)(r===null||!dr.call(r,n))&&Ni(e,n);e.edges=r}}function Bf(e,t){var r=e.reactions??(e.reactions=[]);dr.call(r,t)||r.push(t)}function Ni(e,t){let r=t.reactions;if(r!==null){var n=pa.call(r,e);if(n!==-1){var o=r.length-1;o===0?r=t.reactions=null:(r[n]=r[o],r.pop())}}if(r===null&&(t.f&2)!==0&&(fe===null||!dr.call(fe,t))){var i=t;if((i.f&512)!==0&&(i.f^=512,ct?.delete(i)),i.v!==oe&&Lr(i),Wt&&mo(i)){So(),ue(i,2048),i.dv=null;for(var s=Fe;s!==null;s=s.next)s.records?.delete(i);ct?.delete(i)}za(i),ho(i)}}function ho(e){var t=e.edges;if(t!==null)for(var r=0;r<t.length;r++)Ni(e,t[r])}function or(e){var t=e.f;if((t&16384)===0){ue(e,1024);var r=A;A=e;var n=j?De(e.r):null;if(g){var o=Vt;ni(e.component_function);var i=Yt;Nn(e.dev_stack??Yt)}try{if((t&16777232)!==0?Tf(e):vo(e),Bs(e),(e.f&16384)!==0)return;var s=_s(e);if(e.teardown=typeof s=="function"?s:null,(t&96)===0&&(e.wv=Pn),g&&Pt&&(e.f&2048)!==0&&e.edges!==null)for(var a of e.edges)a.set_during_effect&&(a.wv=ko(),a.set_during_effect=!1)}finally{A=r,j&&Me(n),g&&(ni(o),Nn(i))}}}function v(e){var t=e.f,r=(t&2)!==0,n=!1;Rf?.add(e);var o=null;if(C!==null&&!vt){var i=A!==null&&(A.f&16384)!==0;if(!i&&(Ot===null||!Ot.has(e))){n=r&&(e.f&512)===0&&(C.f&512)!==0;var s=C.deps;if((C.f&2097152)!==0)e.rv<pn&&(e.rv=pn,fe===null&&s!==null&&s[dt]===e?dt++:fe===null?fe=[e]:fe.push(e));else{o=C;var a=C.edges;(a===null||!dr.call(a,e))&&(C.edges=a===null?[e]:[...a,e]),Bf(e,C)}}}if(g){if(!vt&&se===null&&mt&&!mt.warned&&(C===null||(C.f&2097152)===0)&&(mt.effect.f&2097152)===0&&!mt.effect_deps.has(e)){mt.warned=!0,ha(e.label);var f=Bt("traced at");f&&console.warn(f)}if(_o.delete(e),Pt&&!vt&&Ao!==null&&C!==null&&Ao.reaction===C){if(e.trace)e.trace();else if(f=Bt("traced at"),f){var c=Ao.entries.get(e);c===void 0&&(c={traces:[]},Ao.entries.set(e,c));var m=c.traces[c.traces.length-1];f.stack!==m?.stack&&c.traces.push(f)}}}if(_t&&!Yn){var _=Vf(e);if(_!==void 0){if(_.e)throw _.v;return _.v}}var d;if(r){var p=e,w=(p.f&32768)===0;if(n&&(p.f|=512),(t&512)===0&&!w&&lr===0){lr=1;try{F===null?Dn(p):d=Mn(p)}finally{ou()}}else F===null?Dn(p):d=Mn(p);if(d!==void 0&&(p.f&512)===0&&C!==null&&!vt&&(C.f&2097152)!==0){var E=(vn??(vn=new Map)).get(p);vn.set(p,E===void 0||E===d.wv?d.wv:-1)}n&&!w&&(cs(p),Yf(p))}else F!==null&&(d=F.get(e));if(o!==null&&uu(o,e,d===void 0?e.wv:d.wv),d!==void 0&&d!==e){if(d.e)throw d.v;return d.v}if((e.f&8388608)!==0)throw e.v;return e.v}function uu(e,t,r){var n=As(e),o=n.deps;n.dv!==null&&(o===null||!dr.call(o,t))&&(n.deps=o===null?[t]:[...o,t],n.dv.push(r))}function Yf(e){if(e.f|=512,e.edges!==null)for(let t of e.edges)Bf(t,e),(t.f&2)!==0&&(t.f&512)===0&&(cs(t),Yf(t))}function Vf(e){var t=e.wv>Hn?void 0:ce?.reverted_values.get(e);if((e.f&2)===0)return t;var r=e,n=(ce??yo()).derived_cache,o=n.get(r);if(o!==void 0)return o;var i=t??F?.get(r),s=i===void 0?(r.f&67108864)!==0:i.assigned,a=i===void 0&&!s?r.dv:null,f=r.deps??[],c=s||a!==null,m=a?.length??f.length;i??(i={v:r.v,wv:r.wv,e:(r.f&8388608)!==0,assigned:(r.f&67108864)!==0});for(var _=0;c&&_<m;_++){var d=Hf(f[_]);c=a===null?d<=i.wv:d===a[_]}return c?o=i:(On(r),o=Df,i.wv<o.wv&&!i.e&&!o.e&&r.equals.call(i,o.v)&&(o.wv=i.wv)),n.set(r,o),o}function Hf(e){return(Vf(e)??F?.get(e)??e).wv}function ie(e){var t=vt;try{return vt=!0,e()}finally{vt=t}}function Ci(e){if(!(typeof e!="object"||!e||e instanceof EventTarget)){if(We in e)Ri(e);else if(!Array.isArray(e))for(let t in e){let r=e[t];typeof r=="object"&&r&&We in r&&Ri(r)}}}function Ri(e,t=new Set){if(typeof e=="object"&&e!==null&&!(e instanceof EventTarget)&&!t.has(e)){t.add(e),e instanceof Date&&e.getTime();for(let n in e)try{Ri(e[n],t)}catch{}let r=Qr(e);if(r!==Object.prototype&&r!==Array.prototype&&r!==Map.prototype&&r!==Set.prototype&&r!==Date.prototype){let n=Ki(r);for(let o in n){let i=n[o].get;if(i)try{i.call(e)}catch{}}}}}var _u=["allowfullscreen","async","autofocus","autoplay","checked","controls","default","disabled","formnovalidate","indeterminate","inert","ismap","loop","multiple","muted","nomodule","novalidate","open","playsinline","readonly","required","reversed","seamless","selected","webkitdirectory","defer","disablepictureinpicture","disableremoteplayback"];var Uv=[..._u,"formNoValidate","isMap","noModule","playsInline","readOnly","value","volume","defaultValue","defaultChecked","srcObject","noValidate","allowFullscreen","disablePictureInPicture","disableRemotePlayback"];var du=["touchstart","touchmove"];function qf(e){return du.includes(e)}var pu=["$state","$state.raw","$derived","$derived.by"],zv=[...pu,"$state.eager","$state.snapshot","$props","$props.id","$bindable","$effect","$effect.pre","$effect.tracking","$effect.root","$effect.pending","$inspect","$inspect().with","$inspect.trace","$host"];var Oi=Symbol("events"),Vs=Symbol("propagation stopped at"),mu=new Set,zf=new Set;var Di=new Map;function Us(e){var t=new Set,r=n=>{for(var o=0;o<n.length;o++){var i=n[o];if(!t.has(i)){t.add(i);var s=qf(i);for(let c of[e,document]){var a=Di.get(c);a===void 0&&(a=new Map,Di.set(c,a));var f=a.get(i);f===void 0?(c.addEventListener(i,Gf,{passive:s}),a.set(i,1)):a.set(i,f+1)}}}};return r(En(mu)),zf.add(r),()=>{for(var n of t)for(let s of[e,document]){var o=Di.get(s),i=o.get(n);--i==0?(s.removeEventListener(n,Gf),o.delete(n),o.size===0&&Di.delete(s)):o.set(n,i)}zf.delete(r)}}var Hs=null,qs=!1;function Gf(e){var t=this,r=e.cancelBubble;if(!(r&&e[Vs]===t)){r||delete e[Vs];var n=t.ownerDocument,o=e.type,i=e.composedPath?.()||[],s=i[0]||e.target;Hs=e,qs||(qs=!0,setTimeout(()=>{qs=!1,Hs=null}));var a=0,f=Hs===e&&e[Oi];if(f){var c=i.indexOf(f);if(c!==-1&&(t===document||t===window)){e[Oi]=t;return}var m=i.indexOf(t);if(m===-1)return;c<=m&&(a=c)}if(s=i[a]||e.target,s!==t){xe(e,"currentTarget",{configurable:!0,get(){return s||n}});var _=C,d=A;ke(null),Re(null);try{for(var p,w=[];s!==null&&s!==t;){try{var E=s[Oi]?.[o];E!=null&&(!s.disabled||e.target===s)&&E.call(s,e)}catch(u){p?w.push(u):p=u}if(e.cancelBubble){r||(e[Vs]=t);break}a++,s=a<i.length?i[a]:null}if(p){for(let u of w)queueMicrotask(()=>{throw u});throw p}}finally{s=null,e[Oi]=t,delete e.currentTarget,ke(_),Re(d)}}}}var xm=globalThis?.window?.trustedTypes&&globalThis.window.trustedTypes.createPolicy("svelte-trusted-html",{createHTML:e=>e});var Eu=rs?"template":"TEMPLATE";function wt(e,t){var r=A;r.nodes===null&&(r.nodes={start:e,end:t,a:null,t:null})}function jf(e,t){var r=Dt();for(var n of e){if(typeof n=="string"){ae(r,Ms(n));continue}if(n===void 0||n[0][0]==="/"){ae(r,Do(n?n[0].slice(3):""));continue}let[a,f,...c]=n,m=a==="svg"?Tn:a==="math"?Jo:t;var o=ar(a,m,f?.is);for(var i in f)cn(o,i,f[i]);if(c.length>0){var s=ki(o)===Eu?o.content:o;ae(s,jf(c,ki(o)==="foreignObject"?void 0:m))}ae(r,o)}return r}function K(e,t){var r=(t&1)!==0;let n=(t&4)!==0?Tn:(t&8)!==0?Jo:void 0;var o;function i(){var s=jf(e,n);return r?s:Pe(s)}return()=>{if(N)return wt(O,null),O;var s;if($!==null?s=i():(o??(o=i()),s=wf(o,!0)),r){var a=Pe(s),f=_n(s);wt(a,f)}else wt(s,s);return s}}function Wn(e=""){if(!N){var t=Ms(e+"");return wt(t,t),t}var r=O;return ye(r)!==Or?(Ue(r,r=qn()),X(r)):Mo(r),wt(r,r),r}function mn(){if(N)return wt(O,null),O;var e=Dt(),t=Do(""),r=tt();return ae(e,t),ae(e,r),wt(t,r),e}function V(e,t){if(N){var r=A;((r.f&32768)===0||r.nodes.end===null)&&(r.nodes.end=O),Ke();return}e!==null&&Ue(e,t)}var Tu=589824,Wf=!1;var It,Lo,Kt,hn,Oe,$t,Tt,St,Wr,Kn,Xn,J,Kf,Xf,zs,jr,Zf,Gs,Mi,js,Ii=class{constructor(t,r,n,o){B(this,J);P(this,"parent");P(this,"is_pending",!1);P(this,"transform_error");B(this,It);B(this,Lo,N?O:null);B(this,Kt);B(this,hn);B(this,Oe);B(this,$t,null);B(this,Tt,null);B(this,St,null);B(this,Wr,null);P(this,"local_pending_count",0);B(this,Kn,!1);B(this,Xn,[]);P(this,"effect_pending",null);P(this,"effect_pending_subscriber",null);Y(this,It,t),Y(this,Kt,r),Y(this,hn,i=>{var s=A;s.b=this,s.f|=128,n(i)}),this.parent=A.b,this.transform_error=o??this.parent?.transform_error??(i=>i),Y(this,Oe,ft(()=>{if(N){let i=tn(l(this,Lo));Ke();let s=D&&i==="[!";if(i.startsWith("[?")){let f=JSON.parse(i.slice("[?".length));S(this,J,Xf).call(this,f)}else s?S(this,J,Zf).call(this):S(this,J,Kf).call(this)}else S(this,J,Gs).call(this);if(D&&r.pending)return()=>{Yr.delete(this)}},Tu)),N&&Y(this,It,O)}defer_effect(t){l(this,Xn).push(t)}is_ready(t){return t.is_boundary_ready(l(this,$t))}reveal(){if(this.is_pending=!1,D&&Yr.delete(this),l(this,Tt)&&$r(l(this,Tt),()=>{Y(this,Tt,null)}),l(this,Wr)){var t=j?De(l(this,Oe).r):null;try{Ue(l(this,It),l(this,Wr)),Y(this,Wr,null)}finally{j&&Me(t)}}}queue_effects(t){for(let r of l(this,Xn))ue(r,2048),t.push(r);l(this,Xn).length=0}update_effect_pending(t){D&&(this.local_pending_count+=t,!(!this.effect_pending||l(this,Kn))&&(Y(this,Kn,!0),Ye(()=>{Y(this,Kn,!1),this.effect_pending&&Ur(this.effect_pending,this.local_pending_count)})))}error(t){if(t===xt||!Wf||!l(this,Kt).onerror&&!l(this,Kt).failed)throw t;D&&R?.is_fork?(l(this,$t)&&R.skip_effect(l(this,$t)),l(this,Tt)&&R.skip_effect(l(this,Tt)),l(this,St)&&R.skip_effect(l(this,St)),R.oncommit(()=>{S(this,J,jr).call(this)||S(this,J,js).call(this,t)})):S(this,J,js).call(this,t)}};It=new WeakMap,Lo=new WeakMap,Kt=new WeakMap,hn=new WeakMap,Oe=new WeakMap,$t=new WeakMap,Tt=new WeakMap,St=new WeakMap,Wr=new WeakMap,Kn=new WeakMap,Xn=new WeakMap,J=new WeakSet,Kf=function(){var t=N;try{Y(this,$t,me(()=>l(this,hn).call(this,l(this,It))))}catch(r){t&&le(!0),this.error(r)}},Xf=function(t){let r=l(this,Kt).failed,{reset:n,invoke_onerror:o}=S(this,J,zs).call(this,t);Ye(o),r&&Y(this,St,me(()=>{r(l(this,It),()=>t,()=>n)}))},zs=function(t){var r=!1,n=!1;let o=()=>{if(!S(this,J,jr).call(this)){if(r){ba();return}r=!0,n&&Ia(),l(this,St)!==null&&$r(l(this,St),()=>{Y(this,St,null)}),S(this,J,Mi).call(this,()=>{S(this,J,Gs).call(this)})}};return{reset:o,invoke_onerror:()=>{if(!S(this,J,jr).call(this))try{n=!0,l(this,Kt).onerror?.(t,o),n=!1}catch(s){st(s,l(this,Oe)&&l(this,Oe).parent)}}}},jr=function(){return(l(this,Oe).f&33570816)!==0},Zf=function(){let t=l(this,Kt).pending;!D||!t||(this.is_pending=!0,Y(this,Tt,me(()=>t(l(this,It)))),Ye(()=>{if(!S(this,J,jr).call(this)){var r=j?De(l(this,Oe).r):null,n=Y(this,Wr,Dt()),o=tt();ae(n,o);try{Y(this,$t,S(this,J,Mi).call(this,()=>me(()=>l(this,hn).call(this,o))));var i=et.ensure();!D||this.is_ready(i)?this.reveal():Yr.add(this)}catch(s){try{this.error(s)}catch(a){st(a,l(this,Oe).parent)}}finally{j&&Me(r)}}}))},Gs=function(){try{this.local_pending_count=0,Y(this,$t,me(()=>{l(this,hn).call(this,l(this,It))}));let n=D?l(this,Kt).pending:void 0;var t=et.ensure();if(n&&!this.is_ready(t)){this.is_pending=!0;var r=Y(this,Wr,Dt());Gn(l(this,$t),r),Y(this,Tt,me(()=>n(l(this,It)))),Yr.add(this)}}catch(n){this.error(n)}},Mi=function(t){var r=A,n=C,o=W;Re(l(this,Oe)),ke(l(this,Oe)),vr(l(this,Oe).ctx);var i=j?De(l(this,Oe).r):null;try{return et.ensure(),t()}finally{Re(r),ke(n),vr(o),j&&Me(i)}},js=function(t){if(!Wf)return;D&&this.is_pending&&(this.is_pending=!1,Yr.delete(this)),l(this,$t)&&(we(l(this,$t)),Y(this,$t,null)),l(this,Tt)&&(we(l(this,Tt)),Y(this,Tt,null)),l(this,St)&&(we(l(this,St)),Y(this,St,null)),N&&(X(l(this,Lo)),An(),X(tr()));let r=l(this,Kt).failed,n=o=>{if(S(this,J,jr).call(this))return;let{reset:i,invoke_onerror:s}=S(this,J,zs).call(this,o);s(),r&&!S(this,J,jr).call(this)&&Y(this,St,S(this,J,Mi).call(this,()=>{try{return me(()=>{var a=A;a.b=this,a.f|=128,r(l(this,It),()=>o,()=>i)})}catch(a){return st(a,l(this,Oe).parent),null}}))};Ye(()=>{if(!S(this,J,jr).call(this)){var o;try{o=this.transform_error(t)}catch(i){st(i,l(this,Oe)&&l(this,Oe).parent);return}o!==null&&typeof o=="object"&&typeof o.then=="function"?o.then(n,i=>st(i,l(this,Oe)&&l(this,Oe).parent)):n(o)}})};var Ws=!0;function G(e,t){var n;var r=t==null?"":typeof t=="object"?"".concat(t):t;r!==(e[n=io]??(e[n]=it(e)))&&(e[io]=r,gf(e,"".concat(r)))}function Tr(e,t){return Qf(e,t)}function Xs(e,t){t.intro=t.intro??!1;let r=t.target,n=N,o=O;try{for(var i=Pe(r);i&&(ye(i)!==ot||it(i)!=="[");)i=$e(i);if(!i)throw xt;le(!0),X(i);let s=Qf(e,{...t,anchor:i});return D&&R!==null&&R.commit_writes(),le(!1),s}catch(s){if(s instanceof Error&&s.message.split("\n").some(a=>a.startsWith("https://svelte.dev/e/")))throw s;return s!==xt&&console.warn("Failed to hydrate: ",s),t.recover===!1&&Na(),Co(r),le(!1),Tr(e,t)}finally{le(n),X(o)}}function Qf(e,t){if(j&&t.renderer){var r=De(t.renderer);try{return Jf(e,t)}finally{Me(r)}}return Jf(e,t)}function Jf(e,{target:t,anchor:r,props:n={},events:o,context:i,intro:s=!0,transformError:a,renderer:f}){var c=void 0,m=$f(()=>{var _=r??ae(t,tt());new Ii(_,{pending:()=>{}},p=>{yt({});var w=W;if(i&&(w.c=i),o&&(n.$$events=o),N&&wt(p,null),Ws=s,c=e(p,n)||oi(),Ws=!0,N&&(A.nodes.end=O,O===null||ye(O)!==ot||it(O)!=="]"))throw en(),xt;bt()},a);var d=f?null:Us(t);return()=>{if(d?.(),_!==r){var p=Un(_);p&&Is(p,_)}}});return Ks.set(c,m),c}var Ks=new WeakMap;function Zs(e,t){let r=Ks.get(e);return r?(Ks.delete(e),r(t)):(g&&ya(),Promise.resolve())}var ur,Xt,Zt,gn,Fo,Po,Bo,Yo,Sr=class{constructor(t,r=!0){P(this,"anchor");B(this,ur,new Map);B(this,Xt,new Map);B(this,Zt,new Map);B(this,gn,new Set);B(this,Fo,!0);B(this,Po,null);B(this,Bo,t=>{if(l(this,ur).has(t)){var r=j?De(l(this,Po)):null;try{var n=l(this,ur).get(t),o=l(this,Xt).get(n);if(o)zn(o),l(this,gn).delete(n);else{var i=l(this,Zt).get(n);i&&(zn(i.effect),l(this,Xt).set(n,i.effect),l(this,Zt).delete(n),g&&(_n(i.fragment)[ts]=this.anchor),pr(_n(i.fragment)),Ue(this.anchor,i.fragment),o=i.effect,o.f&=-33554433)}l(this,Yo).call(this,t);for(let[s,a]of l(this,Xt)){if(s===n||l(this,gn).has(s))continue;let f=()=>{if(Array.from(l(this,ur).values()).includes(s)){var m=Dt();Gn(a,m),ae(m,tt()),l(this,Zt).set(s,{effect:a,fragment:m})}else we(a);l(this,gn).delete(s),l(this,Xt).delete(s)};l(this,Fo)||!o?(l(this,gn).add(s),$r(a,f,!1)):f()}}finally{j&&Me(r)}}});B(this,Yo,t=>{for(let n of l(this,ur).keys())(n===t||!n.linked)&&l(this,ur).delete(n);let r=Array.from(l(this,ur).values());for(let[n,o]of l(this,Zt))r.includes(n)||(we(o.effect),l(this,Zt).delete(n))});this.anchor=t,Y(this,Fo,r),Y(this,Po,$)}ensure(t,r){var n=R,o=Oo();if(r&&!l(this,Xt).has(t)&&!l(this,Zt).has(t))if(o){var i=Dt(),s=tt();ae(i,s);var a=me(()=>r(s));a.f|=33554432,n.unskip_new_effect(a),l(this,Zt).set(t,{effect:a,fragment:i})}else l(this,Xt).set(t,me(()=>r(this.anchor)));if(l(this,ur).set(n,t),o){for(let[c,m]of l(this,Xt))c===t?n.unskip_effect(m):n.skip_effect(m);for(let[c,m]of l(this,Zt))c===t?n.unskip_effect(m.effect):n.skip_effect(m.effect);n.oncommit(l(this,Bo)),n.ondiscard(l(this,Yo))}else if(N&&(this.anchor=O),l(this,Bo).call(this,n),!D&&n!==null&&n.has_skipped_branches){var f=l(this,Xt).get(t);f!==void 0&&n.unskip_effect(f)}}};ur=new WeakMap,Xt=new WeakMap,Zt=new WeakMap,gn=new WeakMap,Fo=new WeakMap,Po=new WeakMap,Bo=new WeakMap,Yo=new WeakMap;function ze(e,t,r=!1){var n;N&&(n=O,Ke());var o=new Sr(e),i=r?65536:0;function s(a,f){if(N){var c=tn(n);if(a!==parseInt(c.substring(1))){var m=tr();X(m),o.anchor=m,le(!1),o.ensure(a,f),le(!0);return}}o.ensure(a,f)}ft(()=>{var a=!1;t((f,c=0)=>{a=!0,s(c,f)}),a||s(-1,null)},i)}function el(e){var t,r,n="";if(typeof e=="string"||typeof e=="number")n+=e;else if(typeof e=="object")if(Array.isArray(e)){var o=e.length;for(t=0;t<o;t++)e[t]&&(r=el(e[t]))&&(n&&(n+=" "),n+=r)}else for(r in e)e[r]&&(n&&(n+=" "),n+=r);return n}function tl(){for(var e,t,r=0,n="",o=arguments.length;r<o;r++)(e=arguments[r])&&(t=el(e))&&(n&&(n+=" "),n+=t);return n}function Li(e){return typeof e=="object"?tl(e):e??""}var rl=[..." 	\n\r\f\xA0\v\uFEFF"];function nl(e,t,r){var n=e==null?"":""+e;if(t&&(n=n?n+" "+t:t),r){for(var o of Object.keys(r))if(r[o])n=n?n+" "+o:o;else if(n.length)for(var i=o.length,s=0;(s=n.indexOf(o,s))>=0;){var a=s+i;(s===0||rl.includes(n[s-1]))&&(a===n.length||rl.includes(n[a]))?n=(s===0?"":n.substring(0,s))+n.substring(a+1):s=a}}return n===""?null:n}function kr(e,t){return t}function Fu(e,t,r){for(var n=[],o=t.length,i,s=0;s<o;s++){let m=t[s];$r(m,()=>{if(i){if(i.pending.delete(m),i.done.add(m),i.pending.size===0){var _=e.outrogroups;Js(e,En(i.done)),_.delete(i),_.size===0&&(e.outrogroups=null)}}else n.push(m)},!1)}if(n.length===o){var a=r!==null&&e.pending.size===0;if(a){var f=r,c=Un(f);Co(c),ae(c,f),e.items.clear()}Js(e,t,!a)}else{i={pending:new Set(t),done:new Set(n)};for(let m of n)i.pending.delete(m);(e.outrogroups??(e.outrogroups=new Set)).add(i)}}function fl(e){var t=new Set;for(let r of e.pending.values())for(let n of r)t.add(e.items.get(n).e);return t}function Js(e,t,r=!0){for(var n=e.pending.size>0?fl(e):void 0,o=0;o<t.length;o++){var i=t[o];if(n?.has(i)){i.f|=33554432;let s=Dt();Gn(i,s),i!==e.effect.last&&(Jt(e,i.prev,i.next),Jt(e,e.effect.last,i),Jt(e,i,null))}else we(t[o],r)}}function Pu(e,t){if(e.outrogroups!==null){for(let r of e.outrogroups)if(r.pending.has(t)||r.done.has(t))return!0}return!1}var ol=new WeakMap,il={};function sl(){var e=ol.get($??il);if(e)return e;var t=tt();if($){var r=Dt();ae(r,t)}return ol.set($??il,t),t}function Qt(e,t,r,n,o,i=null){var s=e,a=new Map,f=(t&4)!==0,c=$;if(f){var m=e;s=N?X(Pe(m)):ae(m,tt())}N&&Ke();var _=null,d=on(()=>{var x=r();return _r(x)?x:x==null?[]:En(x)});g&&Ct(d,"{#each ...}");var p=new Map,w=!0;function E(x){if((T.effect.f&16384)===0){var y=j?De(c):null;try{T.pending.delete(x);var M=v(d);T.fallback=_,Bu(T,M,s,t,n),_!==null&&(M.length===0?(_.f&33554432)===0?zn(_):(_.f^=33554432,Ho(_,null,s)):$r(_,()=>{_=null}))}finally{j&&Me(y)}h()}}function u(x){T.pending.delete(x),(T.effect.f&16384)===0&&h()}function h(){for(var x,y=T.effect.last;y!==null;){var M=y.prev;if((y.f&32)!==0&&y!==_){if((y.f&33554432)===0)break;x??(x=fl(T)),!x.has(y)&&!Pu(T,y)&&we(y)}y=M}}var b=ft(()=>{var x=v(d),y=x.length;let M=!1;if(N){var te=tn(s)==="[!";te!==(y===0)&&(s=tr(),X(s),le(!1),M=!0)}for(var de=new Set,re=R,pe=Oo(),Q=0;Q<y;Q+=1){N&&ye(O)===ot&&it(O)==="]"&&(s=O,M=!0,le(!1));var q=x[Q],ne=n(q,Q);if(g){var Ft=n(q,Q);ne!==Ft&&ka(String(Q),String(ne),String(Ft))}var Ee=w?null:a.get(ne);Ee?(Ee.v&&Ur(Ee.v,q),Ee.i&&Ur(Ee.i,Q),pe&&re.unskip_effect(Ee.e)):(Ee=Yu(a,w?s:sl(),q,ne,Q,o,t,r),w||(Ee.e.f|=33554432,pe&&re.unskip_new_effect(Ee.e)),a.set(ne,Ee)),de.add(ne)}if(y===0&&i&&!_&&(w?_=me(()=>i(s)):(_=me(()=>i(sl())),_.f|=33554432,pe&&re.unskip_new_effect(_))),pe&&_!==null&&(y===0?re.unskip_effect(_):re.skip_effect(_)),y>de.size&&(g?Vu(x,n):ns("","","")),N&&y>0&&X(tr()),!w){if(p.set(re,de),pe){for(let[er,Cr]of a)de.has(er)||re.skip_effect(Cr.e);re.oncommit(E),re.ondiscard(u)}else if(E(re),!D&&re!==null&&re.has_skipped_branches){for(let er of de){var At=a.get(er);At!==void 0&&re.unskip_effect(At.e)}y===0&&_!==null&&re.unskip_effect(_)}}M&&le(!0),v(d)}),T={effect:b,flags:t,items:a,pending:p,outrogroups:null,fallback:_};w=!1,N&&(s=O)}function Vo(e){for(;e!==null&&(e.f&32)===0;)e=e.next;return e}function Bu(e,t,r,n,o){var i=(n&8)!==0,s=t.length,a=e.items,f=Vo(e.effect.first),c,m=null,_,d=[],p=[],w,E,u,h;if(i)for(h=0;h<s;h+=1)w=t[h],E=o(w,h),u=a.get(E).e,(u.f&33554432)===0&&(u.nodes?.a?.measure(),(_??(_=new Set)).add(u));for(h=0;h<s;h+=1){if(w=t[h],E=o(w,h),u=a.get(E).e,e.outrogroups!==null)for(let Q of e.outrogroups)Q.pending.delete(u),Q.done.delete(u);if((u.f&8192)!==0&&(zn(u),i&&(u.nodes?.a?.unfix(),(_??(_=new Set)).delete(u))),(u.f&33554432)!==0)if(u.f^=33554432,u===f)Ho(u,null,r);else{var b=m?m.next:f;u===e.effect.last&&(e.effect.last=u.prev),u.prev&&(u.prev.next=u.next),u.next&&(u.next.prev=u.prev),Jt(e,m,u),Jt(e,u,b),Ho(u,b,r),m=u,d=[],p=[],f=Vo(m.next);continue}if(u!==f){if(c!==void 0&&c.has(u)){if(d.length<p.length){var T=p[0],x;m=T.prev;var y=d[0],M=d[d.length-1];for(x=0;x<d.length;x+=1)Ho(d[x],T,r);for(x=0;x<p.length;x+=1)c.delete(p[x]);Jt(e,y.prev,M.next),Jt(e,m,y),Jt(e,M,T),f=T,m=M,h-=1,d=[],p=[]}else c.delete(u),Ho(u,f,r),Jt(e,u.prev,u.next),Jt(e,u,m===null?e.effect.first:m.next),Jt(e,m,u),m=u;continue}for(d=[],p=[];f!==null&&f!==u;)(c??(c=new Set)).add(f),p.push(f),f=Vo(f.next);if(f===null)continue}(u.f&33554432)===0&&d.push(u),m=u,f=Vo(u.next)}if(e.outrogroups!==null){for(let Q of e.outrogroups)Q.pending.size===0&&(Js(e,En(Q.done)),e.outrogroups?.delete(Q));e.outrogroups.size===0&&(e.outrogroups=null)}if(f!==null||c!==void 0){var te=[];if(c!==void 0)for(u of c)(u.f&8192)===0&&te.push(u);for(;f!==null;)(f.f&8192)===0&&f!==e.fallback&&te.push(f),f=Vo(f.next);var de=te.length;if(de>0){var re=(n&4)!==0&&s===0?r:null;if(i){for(h=0;h<de;h+=1){var pe=te[h].nodes?.a;pe?.measure(),pe?.capture_size()}for(h=0;h<de;h+=1)te[h].nodes?.a?.set_position();for(h=0;h<de;h+=1)te[h].nodes?.a?.set_transform()}Fu(e,te,re)}}i&&Ye(()=>{if(_!==void 0)for(u of _)u.nodes?.a?.apply()})}function Yu(e,t,r,n,o,i,s,a){var f=(s&1)!==0?(s&16)===0?qr(r,!1,!1):ht(r):null,c=(s&2)!==0?ht(o):null;return g&&f&&(f.trace=()=>{a()[c?.v??o]}),{v:f,i:c,e:me(()=>(i(t,f??r,c??o,a),()=>{e.delete(n)}))}}function Ho(e,t,r){if(e.nodes)for(var n=e.nodes.start,o=e.nodes.end,i=t&&(t.f&33554432)===0?t.nodes.start:r;n!==null;){var s=$e(n);if(Ue(i,n),n===o)return;n=s}}function Jt(e,t,r){t===null?e.effect.first=r:t.next=r,r===null?e.effect.last=t:r.prev=t}function Vu(e,t){let r=new Map,n=e.length;for(let o=0;o<n;o++){let i=t(e[o],o);if(r.has(i)){let s=String(r.get(i)),a=String(o),f=String(i);f.startsWith("[object ")&&(f=null),ns(s,a,f)}r.set(i,o)}}function ea(e,t,r){Mt(()=>{var n=ie(()=>t(e,r?.())||{});if(r&&n?.update){var o=!1,i={};rt(()=>{var s=r();Ci(s),o&&fo(i,s)&&(i=s,n.update(s))}),o=!0}if(n?.destroy)return()=>n.destroy()})}function kt(e,t,r,n,o,i){var s=e[oo];if(N||s!==r||s===void 0||j&&$!==null){var a=nl(r,n,i);(!N||a!==Io(e,"class"))&&(a==null?dn(e,"class"):t?e.className=a:cn(e,"class",a)),e[oo]=r}else if(i&&o!==i)for(var f in i){var c=!!i[f];(o==null||c!==!!o[f])&&xf(e,f,c)}return i}function Pi(e,t,r){if(e==null)return t(void 0),r&&r(void 0),je;let n=ie(()=>e.subscribe(t,r));return n.unsubscribe?()=>n.unsubscribe():n}var Zn=[];function Bi(e,t=je){let r=null,n=new Set;function o(a){if(fo(e,a)&&(e=a,r)){let f=!Zn.length;for(let c of n)c[1](),Zn.push(c,e);if(f){for(let c=0;c<Zn.length;c+=2)Zn[c][0](Zn[c+1]);Zn.length=0}}}function i(a){o(a(e))}function s(a,f=je){let c=[a,f];return n.add(c),n.size===1&&(r=t(o,i)||je),a(e),()=>{n.delete(c),n.size===0&&r&&(r(),r=null)}}return{set:o,update:i,subscribe:s}}function Yi(e){let t;return Pi(e,r=>t=r)(),t}var Vi=!1,ra=Symbol("unmounted");function Ar(e,t,r){let n=r[t]??(r[t]={store:null,source:qr(void 0),unsubscribe:je});if(g&&(n.source.label=t),n.store!==e&&!(ra in r))if(n.unsubscribe(),n.store=e??null,e==null)n.source.v=void 0,n.unsubscribe=je;else{var o=!0;n.unsubscribe=Pi(e,i=>{o?n.source.v=i:br(n.source,i)}),o=!1}return e&&ra in r?Yi(e):v(n.source)}function Nr(){let e={};function t(){Le(()=>{for(var r in e)e[r].unsubscribe();xe(e,ra,{enumerable:!1,value:!0})})}return[e,t]}function na(e){var t=Vi;try{return Vi=!1,[e(),Vi]}finally{Vi=t}}function oa(e,t,r,n){var o=!Ir||(r&2)!==0,i=(r&8)!==0,s=(r&16)!==0,a=n,f=!0,c=void 0,m=()=>s&&o?(c??(c=Fr(n)),v(c)):(f&&(f=!1,a=s?ie(n):n),a);let _;if(i){var d=We in e||no in e;_=Ge(e,t)?.set??(d&&t in e?T=>e[t]=T:void 0)}var p,w=!1;i?[p,w]=na(()=>e[t]):p=e[t],p===void 0&&n!==void 0&&(p=m(),_&&(o&&Ra(t),_(p)));var E;if(o?E=()=>{var T=e[t];return T===void 0?m():(f=!0,T)}:E=()=>{var T=e[t];return T!==void 0&&(a=void 0),T===void 0?a:T},o&&(r&4)===0)return E;if(_){var u=e.$$legacy;return(function(T,x){return arguments.length>0?((!o||!x||u||w)&&_(x?E():T),T):E()})}var h=((r&1)!==0?Fr:on)(E);g&&(h.label=t),i&&v(h);var b=A;return(function(T,x){if(arguments.length>0){let y=x?v(h):o&&i?ir(T):T;return br(h,y),a!==void 0&&(a=y),T}return(b.f&16384)!==0?h.v:v(h)})}function _l(e){return new ia(e)}var Rr,Lt,ia=class{constructor(t){B(this,Rr);B(this,Lt);var r=new Map,n=(s,a)=>{var f=qr(a,!1,!1);return r.set(s,f),f};let o=new Proxy({...t.props||{},$$events:{}},{get(s,a){return v(r.get(a)??n(a,Reflect.get(s,a)))},has(s,a){return a===no?!0:(v(r.get(a)??n(a,Reflect.get(s,a))),Reflect.has(s,a))},set(s,a,f){return br(r.get(a)??n(a,f),f),Reflect.set(s,a,f)}}),i={target:t.target,anchor:t.anchor,props:o,context:t.context,intro:t.intro??!1,recover:t.recover,transformError:t.transformError};Y(this,Lt,t.hydrate?Xs(t.component,i):Tr(t.component,i)),!D&&(!t?.props?.$$host||t.sync===!1)&&Bn(),Y(this,Rr,o.$$events);for(let s of Object.keys(l(this,Lt)))s==="$set"||s==="$destroy"||s==="$on"||xe(this,s,{get(){return l(this,Lt)[s]},set(a){l(this,Lt)[s]=a},enumerable:!0});l(this,Lt).$set=s=>{Object.assign(o,s)},l(this,Lt).$destroy=()=>{Zs(l(this,Lt))}}$set(t){l(this,Lt).$set(t)}$on(t,r){l(this,Rr)[t]=l(this,Rr)[t]||[];let n=(...o)=>r.call(this,...o);return l(this,Rr)[t].push(n),()=>{l(this,Rr)[t]=l(this,Rr)[t].filter(o=>o!==n)}}$destroy(){l(this,Lt).$destroy()}};Rr=new WeakMap,Lt=new WeakMap;var wc;typeof HTMLElement=="function"&&(wc=class extends HTMLElement{constructor(t,r,n){super();P(this,"$$ctor");P(this,"$$s");P(this,"$$c");P(this,"$$cn",!1);P(this,"$$d",{});P(this,"$$r",!1);P(this,"$$p_d",{});P(this,"$$l",{});P(this,"$$l_u",new Map);P(this,"$$me");P(this,"$$shadowRoot",null);this.$$ctor=t,this.$$s=r,n&&(this.$$shadowRoot=this.attachShadow(n))}addEventListener(t,r,n){if(this.$$l[t]=this.$$l[t]||[],this.$$l[t].push(r),this.$$c){let o=this.$$c.$on(t,r);this.$$l_u.set(r,o)}super.addEventListener(t,r,n)}removeEventListener(t,r,n){if(super.removeEventListener(t,r,n),this.$$c){let o=this.$$l_u.get(r);o&&(o(),this.$$l_u.delete(r))}}async connectedCallback(){if(this.$$cn=!0,!this.$$c){let t=function(o){return i=>{let s=ar("slot");o!=="default"&&(s.name=o),V(i,s)}};if(await Promise.resolve(),!this.$$cn||this.$$c)return;let r={},n=xc(this);for(let o of this.$$s)o in n&&(o==="default"&&!this.$$d.children?(this.$$d.children=t(o),r.default=!0):r[o]=t(o));for(let o of this.attributes){let i=this.$$g_p(o.name);i in this.$$d||(this.$$d[i]=sa(i,o.value,this.$$p_d,"toProp"))}for(let o in this.$$p_d)!(o in this.$$d)&&this[o]!==void 0&&(this.$$d[o]=this[o],delete this[o]);this.$$c=_l({component:this.$$ctor,target:this.$$shadowRoot||this,props:{...this.$$d,$$slots:r,$$host:this}}),this.$$me=Ai(()=>{rt(()=>{this.$$r=!0;for(let o of Wi(this.$$c)){if(!this.$$p_d[o]?.reflect)continue;this.$$d[o]=this.$$c[o];let i=sa(o,this.$$d[o],this.$$p_d,"toAttribute");i==null?this.removeAttribute(this.$$p_d[o].attribute||o):this.setAttribute(this.$$p_d[o].attribute||o,i)}this.$$r=!1})});for(let o in this.$$l)for(let i of this.$$l[o]){let s=this.$$c.$on(o,i);this.$$l_u.set(i,s)}this.$$l={}}}attributeChangedCallback(t,r,n){this.$$r||(t=this.$$g_p(t),this.$$d[t]=sa(t,n,this.$$p_d,"toProp"),this.$$c?.$set({[t]:this.$$d[t]}))}disconnectedCallback(){this.$$cn=!1,Promise.resolve().then(()=>{!this.$$cn&&this.$$c&&(this.$$c.$destroy(),this.$$me(),this.$$c=void 0)})}$$g_p(t){return Wi(this.$$p_d).find(r=>this.$$p_d[r].attribute===t||!this.$$p_d[r].attribute&&r.toLowerCase()===t)||t}});function sa(e,t,r,n){let o=r[e]?.type;if(t=o==="Boolean"&&typeof t!="boolean"?t!=null:t,!n||!r[e])return t;if(n==="toAttribute")switch(o){case"Object":case"Array":return t==null?null:JSON.stringify(t);case"Boolean":return t?"":null;case"Number":return t??null;default:return t}else switch(o){case"Object":case"Array":return t&&JSON.parse(t);case"Boolean":return t;case"Number":return t!=null?+t:t;default:return t}}function xc(e){let t={};return e.childNodes.forEach(r=>{t[r.slot||"default"]=!0}),t}if(g){let e=function(t){if(!(t in globalThis)){let r;Object.defineProperty(globalThis,t,{configurable:!0,get:()=>{if(r!==void 0)return r;Ca(t)},set:n=>{r=n}})}};e("$state"),e("$effect"),e("$derived"),e("$inspect"),e("$props"),e("$bindable")}hf();var dl;typeof window<"u"&&((dl=globalThis.__svelte??(globalThis.__svelte={})).v??(dl.v=new Set)).add("5");var _e=e=>typeof e=="number"&&Number.isFinite(e),nt=e=>_e(e)?new Date(e*1e3).toLocaleString("zh-CN",{hour12:!1,timeZoneName:"short"}):"\u672A\u77E5",wn=e=>_e(e)&&e>=0?(e*1e3).toFixed(1)+" ms":"",Hi=e=>e==="system"?"\u7CFB\u7EDF\u9ED8\u8BA4\u8DEF\u5F84":e==="proxy"?"\u663E\u5F0F\u4EE3\u7406\u8DEF\u5F84":e==="local"?"\u672C\u5730\u88AB\u52A8\u89C2\u6D4B":"\u672A\u77E5\u8DEF\u5F84";function Kr(e){if(!_e(e)||e<0)return"\u672A\u77E5";let t=Math.floor(e);return t<60?t+" \u79D2":t<3600?Math.floor(t/60)+" \u5206 "+t%60+" \u79D2":Math.floor(t/3600)+" \u5C0F\u65F6 "+Math.floor(t%3600/60)+" \u5206"}var Jn=e=>e==="success"?"ok":e==="failure"?"fail":"unknown";var bc=K([["circle",{cx:"7",cy:"7",r:"4.4"}],["path",{d:"M7 4.3V7.1L9.1 8.3"}]],5),Ec=K([["path",{d:"M3.2 7.3 5.7 9.8 10.8 4.2"}]],4),$c=K([["path",{d:"M4 4 10 10M10 4 4 10"}]],4),Tc=K([["path",{d:"M5.2 5.5a1.9 1.9 0 1 1 3.1 1.5c-.6.4-1.1.8-1.1 1.6"}],["circle",{cx:"7.2",cy:"10",r:".5"}]],5),Sc=K([["span",null,["svg",{class:"status-icon",viewBox:"0 0 14 14",width:"14",height:"14","aria-hidden":"true",fill:"none",stroke:"currentColor","stroke-width":"1.6","stroke-linecap":"round","stroke-linejoin":"round"},,]," ",,]]);function Qn(e,t){yt(t,!0);let r=oa(t,"stale",3,!1),n=new Map(Object.entries({success:"\u6210\u529F",failure:"\u5931\u8D25",observed:"\u5DF2\u89C2\u6D4B",unknown:"\u672A\u77E5",skipped:"\u5DF2\u8DF3\u8FC7"})),o=new Map(Object.entries({timeout:"\u8D85\u65F6",synthetic_timeout:"\u6A21\u62DF\u8D85\u65F6",dns_error:"DNS \u89E3\u6790\u9519\u8BEF",connect_error:"\u8FDE\u63A5\u9519\u8BEF",tls_error:"TLS \u9519\u8BEF",tls_verify_error:"TLS \u9A8C\u8BC1\u9519\u8BEF",tool_missing:"\u7F3A\u5C11\u5DE5\u5177"})),i=ge(()=>typeof t.error=="string"&&t.status==="failure"?o.get(t.error):void 0);var s=Sc(),a=z(s),f=z(a);{var c=u=>{var h=bc();An(),V(u,h)},m=u=>{var h=Ec();V(u,h)},_=u=>{var h=$c();V(u,h)},d=u=>{var h=Tc();An(),V(u,h)};ze(f,u=>{r()?u(c):t.status==="success"?u(m,1):t.status==="failure"?u(_,2):u(d,-1)})}H(a);var p=I(a),w=I(p);{var E=u=>{var h=Wn();Ce(()=>G(h,"\xB7 ".concat(v(i)??""))),V(u,h)};ze(w,u=>{v(i)&&u(E)})}H(s),Ce((u,h)=>{kt(s,1,"badge ".concat(u??"")),G(p,"".concat(r()&&t.status?"\u5F53\u524D\u672A\u77E5 \xB7 \u5386\u53F2":"").concat(h??""))},[()=>r()?"unknown":Jn(t.status),()=>n.get(t.status??"")??"\u672A\u77E5"]),V(e,s),bt()}var kc=K([["path",{d:"M6 19a4 4 0 0 1-1-8 7 7 0 0 1 14 0 4 4 0 0 1-1 8ZM12 15V8m-3 3 3-3 3 3"}]],4),Ac=K([["path",{d:"M2 7a17 17 0 0 1 20 0L12 20Z",fill:"currentColor"}]],4),Nc=K([["li",null,["span",{class:"path-probe-id"}," "]," ",," ",["span",{class:"path-probe-ms"}," "]]]),Rc=K([["ul",{class:"path-probes"}]]),Cc=K([["p",{class:"muted"},"\u6682\u65E0\u63A2\u6D4B\u6570\u636E"]]),Oc=K([["article",null,["div",{class:"path-head"},["h2",null,["svg",{class:"tile","aria-hidden":"true",viewBox:"0 0 24 24"},,]," "],,]," ",," ",["details",null,["summary",null," "]," ",["p",null," "]]]]);function aa(e,t){yt(t,!0);let r=()=>Ar(t.view,"$view",n),[n,o]=Nr();var i=mn(),s=sr(i);Qt(s,16,()=>["system","proxy"],kr,(a,f)=>{let c=ge(()=>r().samples.filter(q=>q.path===f)),m=ge(()=>!r().fresh||!v(c).length||!v(c).every(r().recent)?void 0:v(c).some(q=>q.status==="failure")?"failure":v(c).every(q=>q.status==="success")?"success":void 0);var _=Oc(),d=z(_),p=z(d),w=z(p),E=z(w);{var u=q=>{var ne=kc();V(q,ne)},h=q=>{var ne=Ac();V(q,ne)};ze(E,q=>{f==="system"?q(u):q(h,-1)})}H(w);var b=I(w);H(p);var T=I(p);{let q=ge(()=>v(m)==="failure"&&v(c).length===1?v(c)[0].error:void 0),ne=ge(()=>!r().fresh&&v(c).length>0);Qn(T,{get status(){return v(m)},get error(){return v(q)},get stale(){return v(ne)}})}H(d);var x=I(d,2);{var y=q=>{var ne=Rc();Qt(ne,21,()=>v(c),Ft=>Ft.id,(Ft,Ee)=>{var At=Nc(),er=z(At),Cr=Z(er,!0),Xr=I(er,2);{var to=cr=>{{let yn=ge(()=>!r().recent(v(Ee)));Qn(cr,{get status(){return v(Ee).status},get error(){return v(Ee).error},get stale(){return v(yn)}})}};ze(Xr,cr=>{(v(c).length>1||!v(m))&&cr(to)})}var ro=I(Xr,2),xn=Z(ro,!0);H(At),Ce(cr=>{G(Cr,v(Ee).id||"\u672A\u77E5\u63A2\u6D4B"),G(xn,cr)},[()=>wn(v(Ee).timings?.total)||"\u672A\u63D0\u4F9B"]),V(Ft,At)}),H(ne),V(q,ne)},M=q=>{var ne=Cc();V(q,ne)};ze(x,q=>{v(c).length?q(y):q(M,-1)})}var te=I(x,2),de=z(te),re=Z(de,!0),pe=I(de,2),Q=Z(pe);H(te),H(_),Ce((q,ne)=>{kt(_,1,"card status-".concat(q??"")),G(b," ".concat(ne??"")),G(re,f==="system"?"\u53EF\u80FD\u7ECF\u8FC7\u4EE3\u7406":"\u4EC5\u6307\u5B9A\u4EE3\u7406\u7AEF\u70B9"),G(Q,"".concat(f==="system"?"\u7CFB\u7EDF\u9ED8\u8BA4\u8DEF\u5F84\u53EF\u80FD\u7ECF\u8FC7 TUN\u3001\u51FA\u53E3\u8282\u70B9\u6216\u7CFB\u7EDF\u4EE3\u7406\uFF0C\u4E0D\u4EE3\u8868\u76F4\u8FDE\u3002":"\u6B64\u5904\u53EA\u89C2\u5BDF\u6307\u5B9A\u4EE3\u7406\u7AEF\u70B9\uFF0C\u4E0D\u4EE3\u8868\u5168\u90E8\u7CFB\u7EDF\u6D41\u91CF\u3002","\u6210\u529F\u4EC5\u9650\u672C\u7EC4\u6700\u8FD1\u63A2\u6D4B\uFF0C\u6837\u672C\u8FC7\u671F\u65F6\u5F53\u524D\u72B6\u6001\u672A\u77E5\u3002"))},[()=>Jn(v(m)),()=>Hi(f)]),V(a,_)}),V(e,i),bt(),o()}var Dc=K([" ",,],1),Mc=K([["p",null," "]]),Ic=K([["details",null,["summary",null,,]," ",,]]),Lc=K([["p",{class:"muted"},"\u5FEB\u7167\u672A\u8BB0\u5F55\u7A7A\u7A97 \xB7 \u5386\u53F2\u8FDE\u7EED\u6027\u672A\u77E5"]]);function fa(e,t){yt(t,!0);let r=()=>Ar(t.view,"$view",n),[n,o]=Nr(),i=d=>d.reason==="collector_restart"?"\u91C7\u96C6\u5668\u91CD\u542F":d.reason==="sleep_or_clock_jump"?"\u4F11\u7720\u6216\u65F6\u949F\u8DF3\u53D8":d.reason||"\u672A\u77E5\u539F\u56E0",s=d=>_e(d.end)&&_e(d.start)?d.end-d.start:null,a=d=>d.reason==="collector_restart"&&(s(d)??0)>=180;var f=mn(),c=sr(f);{var m=d=>{let p=ge(()=>r().gaps[0]);var w=Ic(),E=z(w),u=z(E);{var h=x=>{var y=Wn();Ce((M,te)=>G(y,"".concat(M??""," \xB7 ").concat(te??"")),[()=>i(v(p)),()=>Kr(s(v(p)))]),V(x,y)},b=x=>{var y=Dc(),M=sr(y),te=I(M);{var de=pe=>{var Q=Wn("\xB7 \u542B\u91CD\u542F\u7A7A\u7A97 \u2265 3 \u5206\u949F");V(pe,Q)},re=ge(()=>r().gaps.some(a));ze(te,pe=>{v(re)&&pe(de)})}Ce(()=>G(M,"".concat(r().gaps.length??""," \u6BB5\u7A7A\u7A97"))),V(x,y)};ze(u,x=>{r().gaps.length===1?x(h):x(b,-1)})}H(E);var T=I(E,2);Qt(T,1,()=>r().gaps,kr,(x,y)=>{var M=Mc(),te=Z(M);Ce((de,re,pe,Q,q)=>{kt(M,1,de),G(te,"".concat(re??""," \u2192 ").concat(pe??""," \xB7 ").concat(Q??""," \xB7 ").concat(q??""))},[()=>Li(a(v(y))?"gap-long":"muted"),()=>nt(v(y).start),()=>nt(v(y).end),()=>i(v(y)),()=>Kr(s(v(y)))]),V(x,M)}),H(w),V(d,w)},_=d=>{var p=Lc();V(d,p)};ze(c,d=>{r().gaps.length?d(m):d(_,-1)})}V(e,f),bt(),o()}var Fc=K([["p",{class:"scale muted"}," "]]),Pc=K([["svg",{class:"duration","aria-hidden":"true",viewBox:"0 0 100 8",preserveAspectRatio:"none"},["rect",{height:"8"}]]],4),Bc=K([["div",null,["dt",null," "],["dd",null," "]]]),Yc=K([["dl",{class:"timings"}]]),Vc=K([["p",{class:"muted"}," "]]),Hc=K([["article",null,["div",{class:"row-head"},["h2",null," "],,]," ",["div",{class:"probe-reading"},["div",null,["strong",null," "]," ",["span",{class:"source-kind"}," "]," ",["div",{class:"muted"}," "]]," ",," ",["strong",{class:"duration-value"}," "]]," ",," ",," ",["details",{class:"evidence-fold"},["summary",null,"\u539F\u59CB\u8BC1\u636E"],["pre",{class:"evidence"}," "]]]]),qc=K([["div",{class:"empty"},"\u6682\u65E0\u63A2\u6D4B\u7ED3\u679C \xB7 \u72B6\u6001\u672A\u77E5"]]),Uc=K([,," ",,],1);function la(e,t){yt(t,!0);let r=()=>Ar(t.view,"$view",n),[n,o]=Nr(),i=[["dns","DNS"],["connect","\u8FDE\u63A5"],["tls","TLS"],["first_byte","\u9996\u5B57\u8282"]];function s(u){let h=u.timings?.total;return _e(h)&&h>=0?h:void 0}let a=ge(()=>r().samples.filter(r().recent).map(s).filter(_e)),f=ge(()=>v(a).length>1?Math.max(...v(a)):0);function c(u,h){let b=T=>u.setAttribute("width",String(T));return b(h),{update:b}}function m(u){let h=y=>y!=null&&y!==!1&&y!=="",b=h(u.interface_observation_error)?"\u63A5\u53E3\u89C2\u6D4B\u6709\u8BEF":Array.isArray(u.interfaces)?"\u63A5\u53E3 ".concat(u.interfaces.length," \u4E2A"):"\u63A5\u53E3\u672A\u77E5",T=h(u.route_observation_error)?"\u8DEF\u7531\u89C2\u6D4B\u6709\u8BEF":Array.isArray(u.ipv4_default_routes)?u.ipv4_default_routes.length?"\u6709 IPv4 \u9ED8\u8BA4\u8DEF\u7531":"\u65E0 IPv4 \u9ED8\u8BA4\u8DEF\u7531":"IPv4 \u9ED8\u8BA4\u8DEF\u7531\u672A\u77E5",x=h(u.service_observation_error)?"\u670D\u52A1\u89C2\u6D4B\u6709\u8BEF":u.services==null?"\u670D\u52A1\u89C2\u6D4B\u672A\u77E5":"\u670D\u52A1\u89C2\u6D4B\u65E0\u62A5\u9519";return[b,T,x].join(" \xB7 ")}function _(u){return JSON.stringify({error:u.error??null,http_status:u.http_status??null,timings_seconds:u.timings||{},...u.type==="passive"?{synthetic:u.synthetic??null,platform:u.platform,interfaces:u.interfaces,interface_states:u.interface_states,interface_observation_error:u.interface_observation_error,route_observation_error:u.route_observation_error,services:u.services,service_observation_error:u.service_observation_error,ipv4_default_routes:u.ipv4_default_routes,route_fingerprint:u.route_fingerprint,macos_readonly:u.macos_readonly??null}:{}},null,2)}var d=Uc(),p=sr(d);{var w=u=>{var h=Fc(),b=Z(h);Ce(T=>G(b,"\u8FD1\u671F\u6837\u672C \xB7 \u540C\u4E00\u523B\u5EA6 0 \u2013 ".concat(T??"")),[()=>wn(v(f))]),V(u,h)};ze(p,u=>{v(f)>0&&u(w)})}var E=I(p,2);Qt(E,1,()=>r().samples,u=>u.id,(u,h)=>{let b=ge(()=>!r().recent(v(h))),T=ge(()=>s(v(h))),x=ge(()=>i.filter(([Be])=>wn(v(h).timings?.[Be])));var y=Hc(),M=z(y),te=z(M),de=Z(te,!0),re=I(te);Qn(re,{get status(){return v(h).status},get error(){return v(h).error},get stale(){return v(b)}}),H(M);var pe=I(M,2),Q=z(pe),q=z(Q),ne=Z(q,!0),Ft=I(q,2),Ee=Z(Ft,!0),At=I(Ft,2),er=Z(At,!0);H(Q);var Cr=I(Q,2);{var Xr=Be=>{var Nt=Pc(),Zr=z(Nt);ea(Zr,(Jr,bn)=>c?.(Jr,bn),()=>v(T)/v(f)*100),H(Nt),V(Be,Nt)};ze(Cr,Be=>{v(f)>0&&!v(b)&&v(T)!==void 0&&Be(Xr)})}var to=I(Cr,2),ro=Z(to);H(pe);var xn=I(pe,2);{var cr=Be=>{var Nt=Yc();Qt(Nt,21,()=>v(x),kr,(Zr,Jr)=>{var bn=ge(()=>Ji(v(Jr),2));let yl=()=>v(bn)[0],bl=()=>v(bn)[1];var Gi=Bc(),_a=z(Gi),El=Z(_a,!0),$l=I(_a),Tl=Z($l,!0);H(Gi),Ce(Sl=>{G(El,bl()),G(Tl,Sl)},[()=>wn(v(h).timings?.[yl()])]),V(Zr,Gi)}),H(Nt),V(Be,Nt)};ze(xn,Be=>{v(x).length&&Be(cr)})}var yn=I(xn,2);{var qi=Be=>{var Nt=Vc(),Zr=Z(Nt,!0);Ce(Jr=>G(Zr,Jr),[()=>m(v(h))]),V(Be,Nt)};ze(yn,Be=>{v(h).type==="passive"&&Be(qi)})}var Uo=I(yn,2),Ui=I(z(Uo)),zi=Z(Ui,!0);H(Uo),H(y),Ce((Be,Nt,Zr,Jr,bn)=>{kt(y,1,"card status-".concat(Be??"")),G(de,v(h).id),G(ne,Nt),G(Ee,v(h).type||"\u672A\u77E5"),G(er,Zr),G(ro,"".concat(v(b)?"\u5386\u53F2":"","\u603B\u8017\u65F6 ").concat(Jr??"")),G(zi,bn)},[()=>v(b)?"unknown":Jn(v(h).status),()=>Hi(v(h).path),()=>nt(v(h).observed_at),()=>wn(v(T))||"\u672A\u63D0\u4F9B",()=>_(v(h))]),V(u,y)},u=>{var h=qc();V(u,h)}),V(e,d),bt(),o()}var zc=K([["article",null,["div",{class:"row-head"},["h2",null," "]," ",["span",null," "]]," ",["dl",{class:"details"},["div",null,["dt",null,"\u9996\u6B21\u5931\u8D25"],["dd",null," "]]," ",["div",null,["dt",null,"\u6062\u590D\u786E\u8BA4"],["dd",null," "]]," ",["div",null,["dt",null,"\u89C2\u6D4B\u533A\u95F4"],["dd",null," "]]]," ",["details",{class:"evidence-fold"},["summary",null,"\u4E8B\u4EF6\u8BC1\u636E \xB7 \u6839\u56E0\u672A\u5224\u5B9A"]," ",["dl",{class:"details"},["div",null,["dt",null,"\u4E0A\u6B21\u6210\u529F"],["dd",null," "]]," ",["div",null,["dt",null,"\u8FDE\u7EED\u5931\u8D25\u8FBE\u5230\u9608\u503C"],["dd",null," "]]," ",["div",null,["dt",null,"\u9996\u6B21\u89C2\u5BDF\u5230\u6062\u590D"],["dd",null," "]]]," ",["p",{class:"muted"}," "]]]]),Gc=K([["div",{class:"empty"},"\u5F53\u524D\u5FEB\u7167\u672A\u8BB0\u5F55\u4E8B\u4EF6\uFF1B\u4E0D\u7B49\u540C\u4E8E\u7F51\u7EDC\u4ECE\u672A\u53D1\u751F\u6545\u969C\u3002"]]);function ua(e,t){yt(t,!0);let r=()=>Ar(t.view,"$view",n),[n,o]=Nr();var i=mn(),s=sr(i);Qt(s,1,()=>r().incidents,kr,(a,f)=>{let c=ge(()=>_e(v(f).recovered_at)&&v(f).end_reason==="recovered"),m=ge(()=>v(c)?"\u5DF2\u89C2\u5BDF\u5230\u6062\u590D":v(f).end_reason==="observation_gap"?"\u76D1\u63A7\u4E2D\u65AD \xB7 \u7ED3\u675F\u672A\u77E5":r().fresh?"\u672A\u8BB0\u5F55\u6062\u590D":"\u5F53\u524D\u672A\u77E5 \xB7 \u672A\u8BB0\u5F55\u6062\u590D");var _=zc(),d=z(_),p=z(d),w=Z(p),E=I(p,2),u=Z(E,!0);H(d);var h=I(d,2),b=z(h),T=I(z(b)),x=Z(T,!0);H(b);var y=I(b,2),M=I(z(y)),te=Z(M,!0);H(y);var de=I(y,2),re=I(z(de)),pe=Z(re,!0);H(de),H(h);var Q=I(h,2),q=I(z(Q),2),ne=z(q),Ft=I(z(ne)),Ee=Z(Ft,!0);H(ne);var At=I(ne,2),er=I(z(At)),Cr=Z(er,!0);H(At);var Xr=I(At,2),to=I(z(Xr)),ro=Z(to,!0);H(Xr),H(q);var xn=I(q,2),cr=Z(xn);H(Q),H(_),Ce((yn,qi,Uo,Ui,zi,Be)=>{kt(_,1,"card ".concat(v(c)?"status-ok":"status-unknown")),G(w,"#".concat(v(f).id??"?"??""," \xB7 ").concat((v(f).probe||"\u672A\u77E5\u63A2\u6D4B")??"")),kt(E,1,"badge ".concat(v(c)?"ok":"unknown")),G(u,v(m)),G(x,yn),G(te,qi),G(pe,Uo),G(Ee,Ui),G(Cr,zi),G(ro,Be),G(cr,"\u7ED3\u675F\u539F\u56E0\u4EE3\u7801 \xB7 ".concat(v(f).end_reason??"\u672A\u8BB0\u5F55"??""))},[()=>nt(v(f).first_failure),()=>v(c)?nt(v(f).recovered_at):"\u672A\u77E5",()=>_e(v(f).first_failure)&&v(c)?Kr(v(f).recovered_at-v(f).first_failure):"\u672A\u786E\u5B9A",()=>nt(v(f).last_success),()=>nt(v(f).confirmed_at),()=>nt(v(f).recovery_first)]),V(a,_)},a=>{var f=Gc();V(a,f)}),V(e,i),bt(),o()}var eo=e=>!!e&&typeof e=="object"&&!Array.isArray(e),ca=e=>Array.isArray(e)&&e.every(eo);async function pl(e){if(!e.ok)return null;let t=await e.json();return!eo(t)||t.schema_version!==1||["native_desktop","local_egress_control","channel_management","config_management","network_mutations","daemon"].some(r=>r in t&&typeof t[r]!="boolean")?null:t}async function vl(e){if(!e.ok)throw new Error("snapshot_http_error");let t=await e.json();if(!eo(t)||t.schema_version!==1||!eo(t.collector)||!ca(t.samples)||!ca(t.incidents)||!ca(t.gaps)||t.samples.some(r=>typeof r.id!="string"))throw new Error("invalid_snapshot");return{...t,schema_version:1,collector:t.collector,samples:t.samples,incidents:t.incidents,gaps:t.gaps}}async function ml(e,t,r,n){if(!n())throw new Error("read_only");let o=new AbortController,i=setTimeout(()=>o.abort(),r);try{let s=await fetch(e,{method:"POST",signal:o.signal,cache:"no-store",credentials:"same-origin",headers:{"Content-Type":"application/json",Accept:"application/json"},body:JSON.stringify(t)}),a=await s.json().catch(()=>null);if(!s.ok)throw new Error(eo(a)&&typeof a.error=="string"?a.error:"http_"+s.status);if(!eo(a))throw new Error("invalid_response");return a}finally{clearTimeout(i)}}var hl="nmd-theme";function gl(e){return e==="light"||e==="dark"?e:"system"}function wl(){let e=document.querySelectorAll("[data-theme-choice]");function t(r){let n=document.documentElement;r==="system"?delete n.dataset.theme:n.dataset.theme=r,e.forEach(o=>o.setAttribute("aria-pressed",String(o.dataset.themeChoice===r)))}try{t(gl(localStorage.getItem(hl)))}catch{t("system")}e.forEach(r=>r.addEventListener("click",()=>{let n=gl(r.dataset.themeChoice);t(n);try{localStorage.setItem(hl,n)}catch{}}))}function jc(e){let t=new Date(e*1e3),r=t.toLocaleTimeString("zh-CN",{hour12:!1,hour:"2-digit",minute:"2-digit"});return"".concat(t.getMonth()+1,"/").concat(t.getDate()," ").concat(r)}function xl(e,t,r){let n=y=>document.getElementById(y),o=(y,M)=>{n(y).textContent=M},i=Date.now()/1e3,s=e?.collector,a=s?.data_origin==="demo",f=s?.last_sample_at,c=_e(f)?i-f:null,m=_e(s?.expected_cycle_seconds)?s.expected_cycle_seconds:_e(s?.interval_seconds)?s.interval_seconds:30,_=Math.max(30,m*2),d=!t&&s?.state==="fresh"&&c!==null&&c>=-2&&c<=_,p=y=>d&&_e(y.observed_at)&&i-y.observed_at>=-2&&i-y.observed_at<=_,w=!t&&s&&s.state!=="no_data"&&c!==null&&c>_;if(n("connection").hidden=d,n("snapshot-freshness").hidden=!d,o("snapshot-freshness",d?"".concat(Kr(Math.max(0,c)),"\u524D \xB7 \u6BCF 5 \u79D2\u5237\u65B0"):""),!d){let y=t?"".concat(t," \u5F53\u524D\u72B6\u6001\u672A\u77E5\uFF1B\u65E7\u8BB0\u5F55\u4EC5\u4F9B\u5386\u53F2\u53C2\u8003\u3002"):s&&s.state!=="no_data"?"\u8FC7\u671F\u6216\u65F6\u95F4\u65E0\u6548 \xB7 \u5F53\u524D\u7F51\u7EDC\u672A\u77E5 \xB7 \u91C7\u6837\u6709\u6548\u671F ".concat(_," \u79D2"):"\u5C1A\u65E0\u76D1\u63A7\u6570\u636E\u3002\u7F51\u7EDC\u72B6\u6001\u672A\u77E5\uFF0C\u8BF7\u901A\u8FC7 nmd CLI \u914D\u7F6E\u5E76\u542F\u52A8\u91C7\u96C6\u5668\u3002";o("connection",y)}o("collector-state",a?"\u6A21\u62DF\u6837\u672C":d?"\u6700\u8FD1\u6709\u91C7\u6837":"\u672A\u77E5"),r(a?"unknown":d?"success":w?"stale":"unknown"),o("collector-detail",a?"\u672A\u8FD0\u884C\u771F\u5B9E\u91C7\u96C6\u5668":d?"\u8FDB\u7A0B\u8FD0\u884C\u72B6\u6001\u672A\u9A8C\u8BC1":t?"\u65E0\u6CD5\u786E\u8BA4\u5F53\u524D\u76D1\u63A7\u72B6\u6001":s?.state==="no_data"?"\u5C1A\u65E0\u91C7\u96C6\u8BB0\u5F55":"\u6570\u636E\u4E0D\u65B0\u9C9C\u6216\u672A\u63D0\u4F9B"),n("sample-time").title=_e(f)?nt(f):"",o("sample-time",_e(f)?new Date(f*1e3).toLocaleTimeString("zh-CN",{hour12:!1,hour:"2-digit",minute:"2-digit",second:"2-digit"}):"\u2014"),o("sample-age",c===null?"\u6682\u65E0\u91C7\u6837\u65F6\u95F4":c<-2?"\u91C7\u6837\u65F6\u95F4\u5F02\u5E38":"".concat(Kr(Math.max(0,c)),"\u524D \xB7 \u672C\u5730\u65F6\u533A"));let E=(e?.incidents||[]).slice(0,100),u=E.filter(y=>!_e(y.recovered_at)&&!y.end_reason).length;o("incident-count",d?String(u):"\u672A\u77E5");let h=E.reduce((y,M)=>M.end_reason==="recovered"&&_e(M.recovered_at)?Math.max(y,M.recovered_at):y,-1/0),b=d&&!u&&_e(h),T="\u4EC5\u8BA1\u5FEB\u7167\u5185\u4E8B\u4EF6";o("incident-note",b?"\u6700\u8FD1\u6062\u590D ".concat(jc(h)," \xB7 ").concat(T):T),n("incident-note").title=b?nt(h):"";let x=new Map;for(let y of e?.samples||[])x.has(y.id)||x.set(y.id,y);return{samples:Array.from(x.values()).slice(0,100),incidents:E,gaps:(e?.gaps||[]).slice(0,100),fresh:d,recent:p}}function Wc(){let e=Bi({samples:[],incidents:[],gaps:[],fresh:!1,recent:()=>!1}),t={view:e};return Tr(aa,{target:document.getElementById("paths"),props:t}),Tr(fa,{target:document.getElementById("gaps"),props:t}),Tr(la,{target:document.getElementById("probe-list"),props:t}),Tr(ua,{target:document.getElementById("incident-list"),props:t}),e.set}return Dl(Kc);})();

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
