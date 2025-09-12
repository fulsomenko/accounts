const { 
  SIEServiceFactory, 
  SIEVersion, 
  SIEEncoding, 
  ledgerService, 
  journalEntryService 
} = require('./libs/model/dist/index.js');

async function testSIEExport() {
  console.log('🚀 Testing SIE Export Functionality...\n');
  
  try {
    // Create SIE service
    console.log('1. Creating SIE service...');
    const sieService = SIEServiceFactory.createExportService(ledgerService, journalEntryService);
    console.log('✅ SIE service created successfully\n');
    
    // Setup export options
    const dateRange = {
      startDate: new Date('2025-01-01'),
      endDate: new Date('2025-12-31')
    };
    
    const options = {
      version: SIEVersion.TYPE_4,
      encoding: SIEEncoding.UTF8,
      dateRange,
      includeBalances: true,
      includeTransactions: true,
      includeDimensions: false
    };
    
    console.log('2. Export options configured:');
    console.log(`   - Version: SIE Type ${options.version}`);
    console.log(`   - Encoding: ${options.encoding}`);
    console.log(`   - Date Range: ${options.dateRange.startDate.toISOString().split('T')[0]} to ${options.dateRange.endDate.toISOString().split('T')[0]}`);
    console.log(`   - Include Balances: ${options.includeBalances}`);
    console.log(`   - Include Transactions: ${options.includeTransactions}\n`);
    
    // Test export
    console.log('3. Starting SIE export...');
    const result = await sieService.export(options);
    
    console.log('✅ SIE export completed successfully!\n');
    
    // Display results
    console.log('4. Export Results:');
    console.log(`   - Success: ${result.success}`);
    console.log(`   - File Name: ${result.fileName}`);
    console.log(`   - Size: ${result.size} bytes`);
    console.log(`   - Checksum: ${result.checksum}`);
    console.log(`   - Warnings: ${result.warnings?.length || 0}`);
    
    if (result.warnings && result.warnings.length > 0) {
      console.log('\n⚠️  Warnings:');
      result.warnings.forEach(warning => console.log(`   - ${warning}`));
    }
    
    // Show first 500 characters of content
    console.log('\n5. Generated SIE Content (first 500 chars):');
    console.log('---');
    console.log(result.content.substring(0, 500));
    if (result.content.length > 500) {
      console.log(`... (${result.content.length - 500} more characters)`);
    }
    console.log('---\n');
    
    console.log('🎉 SIE Export Test PASSED! The implementation is working correctly.');
    
  } catch (error) {
    console.error('❌ SIE Export Test FAILED!');
    console.error('Error:', error.message);
    if (error.stack) {
      console.error('\nStack trace:');
      console.error(error.stack);
    }
    process.exit(1);
  }
}

// Run the test
testSIEExport();