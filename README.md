# ProofOfAttendance Circle

## Project Description

ProofOfAttendance Circle is a blockchain-based smart contract system built on Stellar's Soroban platform that transforms event participation into verifiable digital collectibles. This decentralized solution provides communities, conferences, and event organizers with a transparent and immutable way to issue, store, and verify attendance proofs.

Each attendee receives a unique, blockchain-verified proof of attendance that serves as a permanent digital collectible. These proofs can be used for building reputation, unlocking exclusive content, participating in community governance, or simply as memorable keepsakes from meaningful events.

## Project Vision

Our vision is to revolutionize how event participation is recorded and valued by creating a universal, decentralized system for proof of attendance. We aim to:

- **Build Reputation Systems**: Enable individuals to build verifiable on-chain reputation through event participation
- **Foster Community Engagement**: Create stronger bonds within communities through collectible attendance records
- **Democratize Access**: Provide equal access to proof-of-attendance technology for events of all sizes
- **Preserve Memories**: Transform ephemeral event experiences into permanent digital memorabilia
- **Enable Verifiable Credentials**: Offer a trustless way to prove participation in workshops, conferences, and educational events
- **Create Value**: Allow attendees to own and showcase their event participation history

## Key Features

### 1. Issue Attendance Proof

- Event organizers or attendees can mint digital collectibles representing event participation
- Each proof contains:
  - Unique proof ID for identification
  - Event name for context
  - Attendee's blockchain address for ownership
  - Timestamp of issuance for historical record
  - Claim status for verification
- Automatic authentication ensuring only valid attendees receive proofs
- Permanent, immutable records on the Stellar blockchain

### 2. Verify Proof

- Instant verification of attendance proofs using proof ID
- Public accessibility - anyone can verify an attendance claim
- Boolean return value confirming proof validity
- Transparent logging for audit trails
- Perfect for employers, partners, or community members verifying participation

### 3. Retrieve Proof Details

- Comprehensive proof information access including:
  - Unique proof identifier
  - Full event name
  - Attendee's wallet address
  - Issuance timestamp
  - Claim status confirmation
- Graceful error handling for non-existent proofs
- Query-friendly interface for building applications

### 4. Event Statistics

- Real-time tracking of platform metrics:
  - Total number of events recorded
  - Total proofs issued across all events
  - Total claimed collectibles
- Transparent ecosystem insights
- Valuable data for community managers and analysts

### 5. Security & Permanence

- Address-based authentication for proof issuance
- Storage TTL management ensuring long-term data persistence
- Immutable records preventing fraud or manipulation
- Decentralized architecture with no single point of failure
- Stellar blockchain security guarantees

## Contract Details
- Contract Address: CABMBKI4DMHCKTMEWWNZNYWFHTRN2G56ALU6X5LAXT5FRMHTBN5LN5LZ
![alt text](image.png)

## Future Scope

### Phase 1: Enhanced Features

- **Multi-Event Proofs**: Issue batch proofs for multi-day conferences or event series
- **Event Organizer Registry**: Verified organizer system to prevent fraudulent events
- **Proof Transfer**: Enable gifting or trading of attendance proofs between addresses
- **Rich Metadata**: Add event location, speaker information, and custom attributes
- **Event Categories**: Classify events by type (conference, workshop, meetup, concert, etc.)

### Phase 2: Visual & Interactive Elements

- **NFT Integration**: Convert proofs into visual NFTs with custom artwork
- **Dynamic Proofs**: Create evolving collectibles that change based on continued participation
- **Achievement Badges**: Award special badges for milestone attendance (e.g., 10 events attended)
- **Proof Gallery**: Build user profile pages showcasing all collected proofs
- **QR Code Verification**: Generate scannable QR codes for quick proof verification

### Phase 3: Community & Social Features

- **Attendee Networks**: Connect attendees who share event participation
- **Leaderboards**: Rank most active community members by proof collection
- **Event Discovery**: Recommend events based on past attendance patterns
- **Social Sharing**: Share proof collections on social media platforms
- **Collaboration Tools**: Enable co-hosted events with multiple organizers

### Phase 4: Advanced Functionality

- **Proof of Learning**: Issue verified certificates for completed courses or workshops
- **Tiered Access**: Use proof collection to unlock exclusive content or event tiers
- **Governance Integration**: Weight voting power based on participation history
- **Sponsorship Rewards**: Enable sponsors to reward active community members
- **Cross-Platform Identity**: Use proofs as reputation across multiple platforms

### Phase 5: Enterprise & Integration

- **API for Event Platforms**: Integrate with Eventbrite, Meetup, and other platforms
- **University Partnerships**: Issue academic attendance credentials
- **Corporate Training**: Track employee participation in training programs
- **Analytics Dashboard**: Detailed insights for event organizers on attendee engagement
- **White-Label Solutions**: Customizable proof systems for large organizations
- **Mobile App**: Native iOS and Android apps for easy proof claiming and verification

### Phase 6: Web3 Ecosystem

- **DeFi Integration**: Use proof collections as collateral or reputation for DeFi protocols
- **DAO Participation**: Gate DAO membership or voting with specific proof requirements
- **Token Rewards**: Airdrop tokens to holders of specific event proofs
- **Cross-Chain Bridges**: Expand proofs to other blockchain ecosystems
- **Metaverse Integration**: Display proof collections in virtual worlds and metaverse events

---

## Technical Specifications

**Blockchain**: Stellar (Soroban)  
**Language**: Rust  
**SDK**: soroban-sdk  
**Storage**: Instance storage with 5000 ledger TTL  
**Authentication**: Address-based with require_auth()  
**Data Structures**: Efficient key-value storage with enum-based mapping

## Smart Contract Functions

1. **issue_proof(env, event_name, attendee)** → Returns proof_id
2. **verify_proof(env, proof_id)** → Returns bool
3. **get_proof_details(env, proof_id)** → Returns AttendanceProof struct
4. **get_event_stats(env)** → Returns EventStats struct

## Getting Started

### Prerequisites

- Rust toolchain (latest stable version)
- Soroban CLI tools
- Stellar account with test/mainnet tokens
- Basic understanding of blockchain concepts

### Building the Contract

```bash
cargo build --target wasm32-unknown-unknown --release
```

### Running Tests

```bash
cargo test
```

### Deploying to Testnet

```bash
soroban contract deploy \
  --wasm target/wasm32-unknown-unknown/release/proof_of_attendance.wasm \
  --source <YOUR_SECRET_KEY> \
  --rpc-url https://soroban-testnet.stellar.org \
  --network-passphrase "Test SDF Network ; September 2015"
```

### Example Usage

```bash
# Issue a proof
soroban contract invoke \
  --id <CONTRACT_ID> \
  --source <ATTENDEE_SECRET> \
  --fn issue_proof \
  --arg '{"event_name": "Stellar Summit 2025"}' \
  --arg <ATTENDEE_ADDRESS>

# Verify a proof
soroban contract invoke \
  --id <CONTRACT_ID> \
  --fn verify_proof \
  --arg 1
```

---

## Use Cases

- **Tech Conferences**: Issue collectibles for conference attendees
- **Workshops & Bootcamps**: Provide proof of completion for educational events
- **Community Meetups**: Build engagement through collectible attendance records
- **Virtual Events**: Verify participation in online conferences and webinars
- **Music Festivals**: Create memorable digital keepsakes for festival-goers
- **Hackathons**: Prove participation in coding competitions
- **Networking Events**: Build professional reputation through verified attendance

---

## Contributing

We welcome contributions from the community! Please feel free to submit issues, fork the repository, and create pull requests.

---

**License**: MIT  
**Maintainers**: ProofOfAttendance Circle Team  
**Documentation**: [Full Documentation](#)  
**Community**: [Join our Discord](#)

---

_Building the future of event participation on Stellar_ ⭐
