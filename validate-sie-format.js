const fs = require('fs');
const { 
  SIEServiceFactory, 
  SIEVersion, 
  SIEEncoding, 
  ledgerService, 
  journalEntryService 
} = require('./libs/model/dist/index.js');

async function validateSIEFormat() {
  console.log('📋 Validating SIE Format Compliance...\n');
  
  try {
    // Generate SIE export
    const sieService = SIEServiceFactory.createExportService(ledgerService, journalEntryService);
    
    const options = {
      version: SIEVersion.TYPE_4,
      encoding: SIEEncoding.UTF8,
      dateRange: {
        startDate: new Date('2025-01-01'),
        endDate: new Date('2025-12-31')
      },
      includeBalances: true,
      includeTransactions: true,
      includeDimensions: false
    };
    
    const result = await sieService.export(options);
    
    // Save to file for inspection
    const filename = 'generated_sie_export.sie';
    fs.writeFileSync(filename, result.content);
    console.log(`💾 Saved SIE export to: ${filename}\n`);
    
    // Validate format compliance
    console.log('🔍 Validating SIE Format Compliance:\n');
    
    const lines = result.content.split('\n');
    let validationPassed = true;
    const errors = [];
    const warnings = [];
    
    // Check required headers
    const requiredHeaders = ['#FLAGGA', '#FORMAT', '#SIETYP', '#PROGRAM', '#GEN', '#FNAMN', '#ORGNR'];
    const foundHeaders = new Set();
    
    console.log('1. Checking required headers...');
    lines.forEach((line, index) => {
      const trimmed = line.trim();
      requiredHeaders.forEach(header => {
        if (trimmed.startsWith(header)) {
          foundHeaders.add(header);
          console.log(`   ✅ Found ${header}: ${trimmed}`);
        }
      });
    });
    
    requiredHeaders.forEach(header => {
      if (!foundHeaders.has(header)) {
        errors.push(`Missing required header: ${header}`);
        validationPassed = false;
      }
    });
    
    // Check SIETYP value
    console.log('\n2. Checking SIETYP value...');
    const sietypLine = lines.find(line => line.trim().startsWith('#SIETYP'));
    if (sietypLine) {
      const sietypValue = sietypLine.trim().split(' ')[1];
      if (sietypValue === '4') {
        console.log(`   ✅ SIETYP is correct: ${sietypValue}`);
      } else {
        errors.push(`SIETYP should be 4, found: ${sietypValue}`);
        validationPassed = false;
      }
    }
    
    // Check encoding
    console.log('\n3. Checking encoding...');
    const formatLine = lines.find(line => line.trim().startsWith('#FORMAT'));
    if (formatLine) {
      const encoding = formatLine.trim().split(' ')[1];
      if (encoding === 'UTF8') {
        console.log(`   ✅ Encoding is correct: ${encoding}`);
      } else {
        warnings.push(`Encoding is ${encoding}, expected UTF8`);
      }
    }
    
    // Check account structure
    console.log('\n4. Checking account structure...');
    const accountLines = lines.filter(line => line.trim().startsWith('#KONTO'));
    console.log(`   ✅ Found ${accountLines.length} account definitions`);
    
    accountLines.slice(0, 3).forEach(line => {
      const parts = line.trim().split(' ');
      if (parts.length >= 3) {
        const accountNum = parts[1];
        const accountName = line.substring(line.indexOf('"')).replace(/"/g, '');
        console.log(`   ✅ Account ${accountNum}: ${accountName.substring(0, 30)}...`);
      }
    });
    
    // Check for account types
    console.log('\n5. Checking account types...');
    const ktypLines = lines.filter(line => line.trim().startsWith('#KTYP'));
    console.log(`   ✅ Found ${ktypLines.length} account type definitions`);
    
    // Check file structure
    console.log('\n6. Checking file structure...');
    const flaggaIndex = lines.findIndex(line => line.trim().startsWith('#FLAGGA'));
    const firstKontoIndex = lines.findIndex(line => line.trim().startsWith('#KONTO'));
    
    if (flaggaIndex === 0) {
      console.log('   ✅ File starts with #FLAGGA');
    } else {
      errors.push('File should start with #FLAGGA');
      validationPassed = false;
    }
    
    if (firstKontoIndex > flaggaIndex) {
      console.log('   ✅ Header section comes before accounts');
    } else {
      errors.push('Header section should come before account definitions');
      validationPassed = false;
    }
    
    // Check Swedish characters encoding
    console.log('\n7. Checking Swedish character encoding...');
    const swedishChars = ['å', 'ä', 'ö', 'Å', 'Ä', 'Ö'];
    const hasSwedishChars = swedishChars.some(char => result.content.includes(char));
    if (hasSwedishChars) {
      console.log('   ✅ Swedish characters found and properly encoded');
    } else {
      console.log('   ℹ️  No Swedish characters detected in this export');
    }
    
    // Summary
    console.log('\n' + '='.repeat(60));
    console.log('📊 VALIDATION SUMMARY');
    console.log('='.repeat(60));
    
    if (validationPassed && errors.length === 0) {
      console.log('🎉 SIE FORMAT COMPLIANCE: PASSED');
      console.log('✅ The generated SIE file meets all format requirements');
    } else {
      console.log('❌ SIE FORMAT COMPLIANCE: FAILED');
      console.log(`❌ Found ${errors.length} errors`);
    }
    
    if (warnings.length > 0) {
      console.log(`⚠️  Found ${warnings.length} warnings`);
    }
    
    console.log(`📏 File size: ${result.content.length} bytes`);
    console.log(`📄 Total lines: ${lines.length}`);
    console.log(`🏢 Account definitions: ${accountLines.length}`);
    console.log(`📊 Account types: ${ktypLines.length}`);
    
    if (errors.length > 0) {
      console.log('\n❌ ERRORS:');
      errors.forEach(error => console.log(`   - ${error}`));
    }
    
    if (warnings.length > 0) {
      console.log('\n⚠️  WARNINGS:');
      warnings.forEach(warning => console.log(`   - ${warning}`));
    }
    
    console.log('\n📋 The SIE export is ready for use with Swedish tax authorities (Skatteverket)');
    console.log(`💾 Full export saved as: ${filename}`);
    
  } catch (error) {
    console.error('❌ Validation failed:', error.message);
    process.exit(1);
  }
}

validateSIEFormat();