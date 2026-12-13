Feature: Rename a feature
  People allowed to write in a project rename its draft features. The slug follows the title,
  and two features of the same folder cannot have the same title.

  Background:
    Given these people are registered:
      | username |
      | Alice    |
      | Bob      |
    And Alice created the private project "Rocket"
    And Bob is a member of the project "Rocket" with the permission read
    And "root of Rocket" contains the folder "Specs"
    And "Specs" contains the feature "Sign up"
    And "Specs" contains the feature "Log in"

  Scenario: Renaming a feature
    Given I am signed in as Alice
    When I want to rename the feature with:
      | feature | Sign up  |
      | title   | Register |
    Then the answer contains:
      | title | Register |
      | slug  | register |

  Scenario: The folder already has a feature with this title
    Given I am signed in as Alice
    When I want to rename the feature with:
      | feature | Sign up |
      | title   | Log in  |
    Then it fails because the feature already exists

  Scenario: Only draft features can be renamed
    Given the feature "Sign up" is ready to dev
    And I am signed in as Alice
    When I want to rename the feature with:
      | feature | Sign up  |
      | title   | Register |
    Then it fails because the feature is not a draft

  Scenario: Members who may only read cannot rename features
    Given I am signed in as Bob
    When I want to rename the feature with:
      | feature | Sign up  |
      | title   | Register |
    Then it fails because I am not allowed to write in the project

  Scenario: Archived projects cannot be changed
    Given the project "Rocket" is archived
    And I am signed in as Alice
    When I want to rename the feature with:
      | feature | Sign up  |
      | title   | Register |
    Then it fails because the project is archived
