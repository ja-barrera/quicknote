const assert = require('node:assert/strict');
const {imageQueueReducer: reduce, initialImageQueue, MAX_PENDING_IMAGES} = require(process.argv[2]);
const image = n => Object.freeze({width:n,height:n,pngBase64:String(n)});
function run(actions) {
  let state = initialImageQueue;
  for (const action of actions) {
    Object.freeze(state.pending); Object.freeze(state);
    state = reduce(state, action);
    assert.ok(state.pending.length <= MAX_PENDING_IMAGES);
    assert.ok(state.attachment || state.pending.length === 0);
  }
  return state;
}
const receive = n => ({type:'receive',image:image(n)});
assert.equal(run([{type:'accept'},{type:'reject'},{type:'remove'}]).attachment,null);
let s = run([receive(1),receive(2),receive(3),{type:'remove'},receive(4),{type:'reject'},{type:'accept'}]);
assert.equal(s.attachment.width,4); assert.equal(s.pending.length,0);
s = run([...Array.from({length:MAX_PENDING_IMAGES+2},(_,i)=>receive(i+1)),{type:'reject'},receive(99)]);
assert.equal(s.pending.length,MAX_PENDING_IMAGES); assert.equal(s.pending.at(-1).width,99); assert.equal(s.attachment.width,1);
s = run([receive(1),receive(2),{type:'remove'},{type:'remove'},receive(3)]);
assert.equal(s.attachment.width,3); assert.equal(s.pending.length,0);
assert.deepEqual(initialImageQueue,{attachment:null,pending:[],warning:''});
console.log('Image queue regression: all assertions passed');
